use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use module_api::{ActionMode, ModuleCost, ModuleManifest, Permission, MODULE_API_VERSION};

const MODULES_DIR: &str = "crates/modules";
const REGISTRY_PATH: &str = "crates/registry/src/lib.rs";

fn main() {
    let command = std::env::args().nth(1).unwrap_or_else(|| "help".to_string());
    let result = match command.as_str() {
        "validate" => validate_command(),
        "generate" => generate_command(),
        _ => {
            print_usage();
            return;
        }
    };
    if let Err(errors) = result {
        for error in &errors {
            eprintln!("erreur : {error}");
        }
        eprintln!("{} erreur(s) détectée(s)", errors.len());
        std::process::exit(1);
    }
}

fn print_usage() {
    println!("Usage : cargo xtask <validate|generate>");
    println!("  validate  vérifie tous les manifestes de crates/modules/*/module.toml");
    println!("  generate  valide puis génère crates/registry/src/lib.rs");
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask doit se trouver dans rust/")
        .to_path_buf()
}

#[derive(Debug)]
struct DiscoveredModule {
    crate_name: String,
    type_name: String,
    manifest: ModuleManifest,
}

fn validate_command() -> Result<(), Vec<String>> {
    let root = workspace_root();
    let modules = discover(&root.join(MODULES_DIR))?;
    println!(
        "{} manifeste(s) valide(s) : {}",
        modules.len(),
        modules
            .iter()
            .map(|module| module.manifest.id.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}

fn generate_command() -> Result<(), Vec<String>> {
    let root = workspace_root();
    let modules = discover(&root.join(MODULES_DIR))?;
    let source = render_registry(&modules);
    let target = root.join(REGISTRY_PATH);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| vec![format!("{} : {error}", parent.display())])?;
    }
    let up_to_date = fs::read_to_string(&target)
        .map(|existing| existing == source)
        .unwrap_or(false);
    fs::write(&target, source).map_err(|error| vec![format!("{} : {error}", target.display())])?;
    if up_to_date {
        println!("registre déjà à jour : {}", target.display());
    } else {
        println!(
            "registre généré : {} ({} module(s))",
            target.display(),
            modules.len()
        );
    }
    Ok(())
}

fn discover(modules_root: &Path) -> Result<Vec<DiscoveredModule>, Vec<String>> {
    let entries = fs::read_dir(modules_root)
        .map_err(|error| vec![format!("{} : {error}", modules_root.display())])?;
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();

    let mut errors: Vec<String> = Vec::new();
    let mut modules: Vec<DiscoveredModule> = Vec::new();
    let mut seen_ids: BTreeMap<String, String> = BTreeMap::new();
    let mut seen_routes: BTreeMap<String, String> = BTreeMap::new();

    for dir in dirs {
        let dir_name = dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_string();
        if !is_kebab_case(&dir_name) {
            errors.push(format!(
                "{dir_name} : le dossier doit être en kebab-case"
            ));
            continue;
        }
        let manifest_path = dir.join("module.toml");
        let text = match fs::read_to_string(&manifest_path) {
            Ok(text) => text,
            Err(error) => {
                errors.push(format!("{} : {error}", manifest_path.display()));
                continue;
            }
        };
        let manifest: ModuleManifest = match toml::from_str(&text) {
            Ok(manifest) => manifest,
            Err(error) => {
                errors.push(format!("{} : TOML invalide : {error}", manifest_path.display()));
                continue;
            }
        };

        let crate_name = crate_ident(&dir_name);
        let type_name = type_ident(&dir_name);

        let before = errors.len();
        validate_module(&dir, &dir_name, &crate_name, &manifest, &mut errors);

        if manifest.id == dir_name {
            if let Some(previous) = seen_ids.insert(manifest.id.clone(), dir_name.clone()) {
                errors.push(format!(
                    "identifiant de module dupliqué : {} ({} et {})",
                    manifest.id, previous, dir_name
                ));
            }
        }
        if !manifest.ui.route.is_empty() {
            if let Some(previous) = seen_routes.insert(manifest.ui.route.clone(), dir_name.clone()) {
                errors.push(format!(
                    "route d'interface dupliquée : {} ({} et {})",
                    manifest.ui.route, previous, dir_name
                ));
            }
        }

        if errors.len() == before {
            modules.push(DiscoveredModule {
                crate_name,
                type_name,
                manifest,
            });
        }
    }

    if errors.is_empty() {
        Ok(modules)
    } else {
        Err(errors)
    }
}

fn validate_module(
    dir: &Path,
    dir_name: &str,
    crate_name: &str,
    manifest: &ModuleManifest,
    errors: &mut Vec<String>,
) {
    validate_manifest_fields(dir_name, manifest, errors);

    let cargo_path = dir.join("Cargo.toml");
    match fs::read_to_string(&cargo_path) {
        Ok(text) => match toml::from_str::<toml::Value>(&text) {
            Ok(value) => {
                let package_name = value
                    .get("package")
                    .and_then(|package| package.get("name"))
                    .and_then(|name| name.as_str());
                if package_name != Some(crate_name) {
                    errors.push(format!(
                        "{dir_name} : Cargo.toml doit déclarer package.name = \"{crate_name}\""
                    ));
                }
            }
            Err(error) => {
                errors.push(format!("{} : TOML invalide : {error}", cargo_path.display()));
            }
        },
        Err(error) => errors.push(format!("{} : {error}", cargo_path.display())),
    }
    if !dir.join("src").join("lib.rs").is_file() {
        errors.push(format!(
            "{dir_name} : src/lib.rs manquant (type attendu {})",
            type_ident(dir_name)
        ));
    }
}

fn validate_manifest_fields(dir_name: &str, manifest: &ModuleManifest, errors: &mut Vec<String>) {
    let prefix = dir_name;
    if manifest.id.trim().is_empty() {
        errors.push(format!("{prefix} : id vide"));
    } else if !is_kebab_case(&manifest.id) {
        errors.push(format!(
            "{prefix} : id « {} » doit être en kebab-case",
            manifest.id
        ));
    } else if manifest.id != dir_name {
        errors.push(format!(
            "{prefix} : id « {} » doit correspondre au dossier « {dir_name} »",
            manifest.id
        ));
    }

    if manifest.name_key.trim().is_empty() || !manifest.name_key.starts_with("module.") {
        errors.push(format!(
            "{prefix} : name_key doit commencer par « module. »"
        ));
    }

    if !is_basic_semver(&manifest.version) {
        errors.push(format!(
            "{prefix} : version « {} » invalide (attendu x.y.z)",
            manifest.version
        ));
    }

    if manifest.api_version != MODULE_API_VERSION {
        errors.push(format!(
            "{prefix} : api_version {} incompatible (attendu {MODULE_API_VERSION})",
            manifest.api_version
        ));
    }

    if manifest.platforms.is_empty() {
        errors.push(format!("{prefix} : platforms vide"));
    } else {
        let mut platforms = BTreeSet::new();
        for platform in &manifest.platforms {
            if platform != "windows" {
                errors.push(format!(
                    "{prefix} : plateforme « {platform} » non prise en charge par le prototype (windows uniquement)"
                ));
            }
            if !platforms.insert(platform.as_str()) {
                errors.push(format!("{prefix} : plateforme dupliquée « {platform} »"));
            }
        }
        if !platforms.contains("windows") {
            errors.push(format!("{prefix} : la plateforme « windows » est requise"));
        }
    }

    let mut permissions = BTreeSet::new();
    for permission in &manifest.permissions {
        if !permissions.insert(permission.as_str()) {
            errors.push(format!("{prefix} : permission dupliquée « {permission} »"));
        }
        if *permission != Permission::FsRead {
            errors.push(format!(
                "{prefix} : permission « {permission} » non accordée par le noyau du prototype (fs-read uniquement)"
            ));
        }
    }

    if manifest.cost != ModuleCost::Free {
        errors.push(format!(
            "{prefix} : coût « {:?} » non pris en charge par le prototype (free uniquement)",
            manifest.cost
        ));
    }

    if manifest.ui.route.trim().is_empty() || !manifest.ui.route.starts_with('/') {
        errors.push(format!(
            "{prefix} : ui.route doit commencer par « / »"
        ));
    }
    if manifest.ui.icon.trim().is_empty() {
        errors.push(format!("{prefix} : ui.icon vide"));
    }

    if manifest.actions.is_empty() {
        errors.push(format!("{prefix} : au moins une action est requise"));
    }
    let mut action_ids = BTreeSet::new();
    for action in &manifest.actions {
        if action.id.trim().is_empty() || !is_snake_case(&action.id) {
            errors.push(format!(
                "{prefix} : action.id « {} » doit être en snake_case",
                action.id
            ));
        }
        if !action_ids.insert(action.id.as_str()) {
            errors.push(format!("{prefix} : action dupliquée « {} »", action.id));
        }
        if action.label_key.trim().is_empty() {
            errors.push(format!("{prefix}/{} : label_key vide", action.id));
        }
        if action.description_key.trim().is_empty() {
            errors.push(format!("{prefix}/{} : description_key vide", action.id));
        }
        if action.default_mode != ActionMode::Preview {
            errors.push(format!(
                "{prefix}/{} : default_mode {:?} refusé (preview uniquement dans le prototype)",
                action.id, action.default_mode
            ));
        }
    }

    if !manifest.automation_actions.is_empty() {
        errors.push(format!(
            "{prefix} : automation_actions non prises en charge par le prototype"
        ));
    }
}

fn render_registry(modules: &[DiscoveredModule]) -> String {
    let mut out = String::new();
    out.push_str("// @generated by `cargo xtask generate` — ne pas modifier manuellement.\n");
    out.push_str("use std::sync::Arc;\n\n");
    out.push_str("use commander_core::{CoreError, ModuleRegistry};\n");
    for module in modules {
        out.push_str(&format!(
            "use {}::{};\n",
            module.crate_name, module.type_name
        ));
    }
    out.push_str(
        "\npub fn register_generated_modules(registry: &mut ModuleRegistry) -> Result<(), CoreError> {\n",
    );
    for module in modules {
        out.push_str(&format!(
            "    registry.register(Arc::new({}::new().map_err(CoreError::Module)?))?;\n",
            module.type_name
        ));
    }
    out.push_str("    Ok(())\n}\n\n");
    out.push_str("pub fn build_registry() -> Result<ModuleRegistry, CoreError> {\n");
    out.push_str("    let mut registry = ModuleRegistry::new();\n");
    out.push_str("    register_generated_modules(&mut registry)?;\n");
    out.push_str("    Ok(registry)\n");
    out.push_str("}\n");
    out
}

fn crate_ident(dir_name: &str) -> String {
    dir_name.replace('-', "_")
}

fn type_ident(dir_name: &str) -> String {
    let mut name = String::new();
    for part in dir_name.split('-').filter(|part| !part.is_empty()) {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            name.extend(first.to_uppercase());
            name.push_str(chars.as_str());
        }
    }
    name.push_str("Module");
    name
}

fn is_kebab_case(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('-')
        && !value.ends_with('-')
        && !value.contains("--")
        && value
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

fn is_snake_case(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('_')
        && !value.ends_with('_')
        && !value.contains("__")
        && value
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
}

fn is_basic_semver(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk_space_manifest() -> ModuleManifest {
        let path = workspace_root()
            .join(MODULES_DIR)
            .join("disk-space")
            .join("module.toml");
        let text = fs::read_to_string(path).unwrap();
        toml::from_str(&text).unwrap()
    }

    #[test]
    fn converts_names() {
        assert_eq!(crate_ident("disk-space"), "disk_space");
        assert_eq!(type_ident("disk-space"), "DiskSpaceModule");
        assert_eq!(type_ident("disk-space-two"), "DiskSpaceTwoModule");
    }

    #[test]
    fn accepts_the_disk_space_manifest() {
        let manifest = disk_space_manifest();
        let mut errors = Vec::new();
        validate_manifest_fields("disk-space", &manifest, &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn rejects_invalid_manifest_fields() {
        let mut manifest = disk_space_manifest();
        manifest.id = "other-id".to_string();
        manifest.api_version = 2;
        manifest.permissions = vec![Permission::FsRead, Permission::FsWriteOutput, Permission::FsRead];
        manifest.cost = ModuleCost::Pro;
        manifest.platforms = vec!["linux".to_string()];
        manifest.ui.route = "no-slash".to_string();
        manifest.actions[0].default_mode = ActionMode::Execute;
        manifest
            .automation_actions
            .push(module_api::AutomationAction {
                id: "a".to_string(),
                title_key: "t".to_string(),
            });
        let mut errors = Vec::new();
        validate_manifest_fields("disk-space", &manifest, &mut errors);
        let joined = errors.join("\n");
        for expected in [
            "doit correspondre au dossier",
            "api_version 2",
            "permission dupliquée",
            "fs-write-output",
            "free uniquement",
            "linux",
            "windows",
            "ui.route",
            "preview uniquement",
            "automation_actions",
        ] {
            assert!(
                joined.contains(expected),
                "attendu « {expected} » dans :\n{joined}"
            );
        }
    }

    #[test]
    fn rejects_duplicate_action_ids_and_bad_name_keys() {
        let mut manifest = disk_space_manifest();
        manifest.name_key = "name".to_string();
        manifest.version = "1.0".to_string();
        let duplicate = manifest.actions[0].clone();
        manifest.actions.push(duplicate);
        let mut errors = Vec::new();
        validate_manifest_fields("disk-space", &manifest, &mut errors);
        let joined = errors.join("\n");
        assert!(joined.contains("name_key"));
        assert!(joined.contains("version"));
        assert!(joined.contains("action dupliquée"));
    }

    #[test]
    fn discovers_workspace_modules_and_generates_registry() {
        let root = workspace_root();
        let modules = discover(&root.join(MODULES_DIR)).unwrap();
        assert_eq!(modules.len(), 1);
        assert_eq!(modules[0].manifest.id, "disk-space");
        assert_eq!(modules[0].crate_name, "disk_space");
        assert_eq!(modules[0].type_name, "DiskSpaceModule");
        let generated = render_registry(&modules);
        assert!(generated.contains("use disk_space::DiskSpaceModule;"));
        assert!(generated.contains("DiskSpaceModule::new().map_err(CoreError::Module)?"));
        let current = fs::read_to_string(root.join(REGISTRY_PATH)).unwrap();
        assert_eq!(
            current, generated,
            "crates/registry/src/lib.rs n'est pas à jour : exécuter `cargo xtask generate`"
        );
    }

    #[test]
    fn rejects_duplicate_ids_and_routes_across_modules() {
        let temp = tempfile::tempdir().unwrap();
        let modules_root = temp.path().join("modules");
        let manifest_text = fs::read_to_string(
            workspace_root()
                .join(MODULES_DIR)
                .join("disk-space")
                .join("module.toml"),
        )
        .unwrap();
        let mut duplicate = manifest_text.replace(
            "id = \"disk-space\"",
            "id = \"disk-space-copy\"",
        );
        duplicate = duplicate.replace("/modules/disk-space", "/modules/disk-space-copy");
        for (dir_name, text) in [("disk-space", &manifest_text), ("disk-space-copy", &duplicate)] {
            let dir = modules_root.join(dir_name);
            fs::create_dir_all(dir.join("src")).unwrap();
            fs::write(dir.join("module.toml"), text).unwrap();
            fs::write(dir.join("src/lib.rs"), "").unwrap();
            fs::write(
                dir.join("Cargo.toml"),
                format!(
                    "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
                    dir_name.replace('-', "_")
                ),
            )
            .unwrap();
        }
        // Both manifests share the same name_key, which is not unique by design,
        // so only ids/routes matter; force a route collision by copying the route.
        let collided = duplicate.replace("/modules/disk-space-copy", "/modules/disk-space");
        fs::write(
            modules_root.join("disk-space-copy").join("module.toml"),
            collided,
        )
        .unwrap();
        let errors = discover(&modules_root).unwrap_err();
        let joined = errors.join("\n");
        assert!(
            joined.contains("route d'interface dupliquée"),
            "attendu collision de route dans :\n{joined}"
        );
    }
}
