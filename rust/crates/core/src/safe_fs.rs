use std::fmt;
use std::fs::{self, File, Metadata};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use module_api::{FsCapability, FsEntry, FsEntryKind, ModuleError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SafeFsError {
    Traversal(String),
    LinkRefused(String),
    NotFound(String),
    PermissionDenied(String),
    NotADirectory(String),
    NotAFile(String),
    Io(String),
}

impl fmt::Display for SafeFsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Traversal(path) => write!(f, "traversée de chemin refusée : {path}"),
            Self::LinkRefused(path) => write!(f, "lien ou point de jonction refusé : {path}"),
            Self::NotFound(path) => write!(f, "introuvable : {path}"),
            Self::PermissionDenied(path) => write!(f, "accès refusé : {path}"),
            Self::NotADirectory(path) => write!(f, "n'est pas un dossier : {path}"),
            Self::NotAFile(path) => write!(f, "n'est pas un fichier : {path}"),
            Self::Io(message) => write!(f, "entrée/sortie : {message}"),
        }
    }
}

impl std::error::Error for SafeFsError {}

impl From<SafeFsError> for ModuleError {
    fn from(value: SafeFsError) -> Self {
        match value {
            SafeFsError::Traversal(msg) | SafeFsError::LinkRefused(msg) => {
                ModuleError::PathRefused(msg)
            }
            SafeFsError::NotFound(msg) => ModuleError::NotFound(msg),
            SafeFsError::PermissionDenied(msg) => ModuleError::AccessDenied(msg),
            SafeFsError::NotADirectory(msg) | SafeFsError::NotAFile(msg) => {
                ModuleError::InvalidRequest(msg)
            }
            SafeFsError::Io(msg) => ModuleError::Internal(msg),
        }
    }
}

/// Read-only capability rooted at one canonical directory chosen by the user.
/// Every relative path is validated component by component and links or
/// junctions are never followed.
pub struct SafeFs {
    root: PathBuf,
}

impl SafeFs {
    pub fn new(root: impl AsRef<Path>) -> Result<Self, SafeFsError> {
        let root = root.as_ref();
        let meta = fs::symlink_metadata(root).map_err(|e| map_io(e, root))?;
        if is_link_or_reparse(&meta) {
            return Err(SafeFsError::LinkRefused(root.display().to_string()));
        }
        if !meta.is_dir() {
            return Err(SafeFsError::NotADirectory(root.display().to_string()));
        }
        let canonical = fs::canonicalize(root).map_err(|e| map_io(e, root))?;
        Ok(Self { root: canonical })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn resolve(&self, relative_path: &str) -> Result<PathBuf, SafeFsError> {
        let rel = Path::new(relative_path);
        if rel.is_absolute() {
            return Err(SafeFsError::Traversal(relative_path.to_string()));
        }

        let mut clean = PathBuf::new();
        for component in rel.components() {
            match component {
                Component::Normal(part) => clean.push(part),
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(SafeFsError::Traversal(relative_path.to_string()));
                }
            }
        }

        let mut current = self.root.clone();
        for component in clean.components() {
            if let Component::Normal(part) = component {
                current.push(part);
                let meta = fs::symlink_metadata(&current).map_err(|e| map_io(e, &clean))?;
                if is_link_or_reparse(&meta) {
                    return Err(SafeFsError::LinkRefused(clean.display().to_string()));
                }
            }
        }

        let canonical = fs::canonicalize(&current).map_err(|e| map_io(e, &clean))?;
        if !canonical.starts_with(&self.root) {
            return Err(SafeFsError::Traversal(clean.display().to_string()));
        }
        Ok(canonical)
    }
}

impl FsCapability for SafeFs {
    fn list_directory(&self, relative_path: &str) -> Result<Vec<FsEntry>, ModuleError> {
        let dir = self.resolve(relative_path).map_err(ModuleError::from)?;
        let meta = fs::symlink_metadata(&dir).map_err(|e| map_io(e, &dir))?;
        if is_link_or_reparse(&meta) {
            return Err(SafeFsError::LinkRefused(relative_path.to_string()).into());
        }
        if !meta.is_dir() {
            return Err(SafeFsError::NotADirectory(relative_path.to_string()).into());
        }

        let mut entries = Vec::new();
        let iterator = fs::read_dir(&dir).map_err(|e| map_io(e, &dir))?;
        let prefix = relative_path.trim_end_matches(['/', '\\']);
        for item in iterator {
            let item = item.map_err(|e| map_io(e, &dir))?;
            let name = match item.file_name().to_str() {
                Some(name) => name.to_string(),
                None => continue,
            };
            let child_meta = fs::symlink_metadata(item.path()).map_err(|e| map_io(e, &dir))?;
            if is_link_or_reparse(&child_meta) {
                continue;
            }
            let kind = if child_meta.is_dir() {
                FsEntryKind::Directory
            } else if child_meta.is_file() {
                FsEntryKind::File
            } else {
                continue;
            };
            let child_rel = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            entries.push(FsEntry {
                relative_path: child_rel,
                name,
                kind,
                size_bytes: if kind == FsEntryKind::File {
                    child_meta.len()
                } else {
                    0
                },
            });
        }
        entries.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        Ok(entries)
    }

    fn open_read(&self, relative_path: &str) -> Result<Box<dyn Read + Send>, ModuleError> {
        let path = self.resolve(relative_path).map_err(ModuleError::from)?;
        let meta = fs::symlink_metadata(&path).map_err(|e| map_io(e, &path))?;
        if is_link_or_reparse(&meta) {
            return Err(SafeFsError::LinkRefused(relative_path.to_string()).into());
        }
        if !meta.is_file() {
            return Err(SafeFsError::NotAFile(relative_path.to_string()).into());
        }
        let file = File::open(&path).map_err(|e| map_io(e, &path))?;
        Ok(Box::new(file))
    }
}

fn map_io(error: std::io::Error, path: &Path) -> SafeFsError {
    let label = path.display().to_string();
    match error.kind() {
        std::io::ErrorKind::NotFound => SafeFsError::NotFound(label),
        std::io::ErrorKind::PermissionDenied => SafeFsError::PermissionDenied(label),
        _ => SafeFsError::Io(format!("{label} ({})", error.kind())),
    }
}

fn is_link_or_reparse(meta: &Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, bytes: &[u8]) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn refuses_parent_and_absolute_traversal() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("root");
        fs::create_dir_all(&root).unwrap();
        write(&temp.path().join("outside.txt"), b"outside");
        write(&root.join("inside.txt"), b"inside");

        let safe = SafeFs::new(&root).unwrap();
        assert!(matches!(
            safe.open_read("../outside.txt"),
            Err(ModuleError::PathRefused(_))
        ));
        let absolute = temp.path().join("outside.txt").display().to_string();
        assert!(matches!(
            safe.open_read(&absolute),
            Err(ModuleError::PathRefused(_))
        ));
        assert!(matches!(
            safe.list_directory(".."),
            Err(ModuleError::PathRefused(_))
        ));

        let mut content = String::new();
        safe.open_read("inside.txt")
            .unwrap()
            .read_to_string(&mut content)
            .unwrap();
        assert_eq!(content, "inside");
    }

    #[cfg(windows)]
    fn make_junction(link: &Path, target: &Path) {
        let status = std::process::Command::new("cmd")
            .args([
                "/C",
                "mklink",
                "/J",
                &link.display().to_string(),
                &target.display().to_string(),
            ])
            .output()
            .unwrap();
        assert!(
            status.status.success(),
            "mklink /J a échoué : {}",
            String::from_utf8_lossy(&status.stderr)
        );
    }

    #[cfg(not(windows))]
    fn make_junction(link: &Path, target: &Path) {
        std::os::unix::fs::symlink(target, link).unwrap();
    }

    #[test]
    fn refuses_junction_outside_scope_and_hides_it_from_listing() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("root");
        let outside = temp.path().join("outside");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        write(&outside.join("secret.txt"), b"secret");
        write(&root.join("keep.txt"), b"keep");
        let link = root.join("escape");
        make_junction(&link, &outside);

        let safe = SafeFs::new(&root).unwrap();
        assert!(matches!(
            safe.open_read("escape/secret.txt"),
            Err(ModuleError::PathRefused(_))
        ));
        assert!(matches!(
            safe.list_directory("escape"),
            Err(ModuleError::PathRefused(_))
        ));
        let listing = safe.list_directory("").unwrap();
        assert_eq!(listing.len(), 1);
        assert_eq!(listing[0].name, "keep.txt");

        assert!(matches!(
            SafeFs::new(&link),
            Err(SafeFsError::LinkRefused(_))
        ));
    }

    #[test]
    fn lists_directories_and_files_with_relative_paths() {
        let temp = tempfile::tempdir().unwrap();
        write(&temp.path().join("a.txt"), b"abc");
        write(&temp.path().join("sub/b.txt"), b"hello");

        let safe = SafeFs::new(temp.path()).unwrap();
        let root_entries = safe.list_directory("").unwrap();
        assert_eq!(root_entries.len(), 2);
        assert!(root_entries.iter().any(|e| e.relative_path == "a.txt"
            && e.kind == FsEntryKind::File
            && e.size_bytes == 3));
        assert!(root_entries.iter().any(|e| e.relative_path == "sub"
            && e.kind == FsEntryKind::Directory));
        let sub_entries = safe.list_directory("sub").unwrap();
        assert_eq!(sub_entries[0].relative_path, "sub/b.txt");
        assert_eq!(sub_entries[0].size_bytes, 5);
    }
}
