//! Minimal Windows platform services. No administrator privilege, no service,
//! no raw filesystem capability is exposed to modules from here.

use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum PlatformError {
    AppDataUnavailable,
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AppDataUnavailable => {
                write!(f, "variable d'environnement LOCALAPPDATA introuvable")
            }
        }
    }
}

impl std::error::Error for PlatformError {}

pub fn platform_name() -> &'static str {
    "windows"
}

pub fn app_data_dir() -> Result<PathBuf, PlatformError> {
    let base = std::env::var_os("LOCALAPPDATA").ok_or(PlatformError::AppDataUnavailable)?;
    if base.is_empty() {
        return Err(PlatformError::AppDataUnavailable);
    }
    Ok(PathBuf::from(base).join("Commander"))
}

pub fn pick_folder(title: Option<&str>) -> Option<String> {
    let mut dialog = rfd::FileDialog::new();
    if let Some(title) = title {
        dialog = dialog.set_title(title);
    }
    dialog
        .pick_folder()
        .map(|path| path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_windows_platform() {
        assert_eq!(platform_name(), "windows");
    }

    #[test]
    fn app_data_dir_uses_local_app_data() {
        if std::env::var_os("LOCALAPPDATA").is_some() {
            let dir = app_data_dir().unwrap();
            assert_eq!(dir.file_name().and_then(|name| name.to_str()), Some("Commander"));
        }
    }
}
