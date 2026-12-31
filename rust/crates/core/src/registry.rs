use std::collections::BTreeMap;
use std::sync::Arc;

use module_api::{ModuleManifest, ToolboxModule, MODULE_API_VERSION};

use crate::error::CoreError;

pub struct ModuleRegistry {
    modules: BTreeMap<String, Arc<dyn ToolboxModule>>,
}

impl Default for ModuleRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ModuleRegistry {
    pub fn new() -> Self {
        Self {
            modules: BTreeMap::new(),
        }
    }

    pub fn register(&mut self, module: Arc<dyn ToolboxModule>) -> Result<(), CoreError> {
        let manifest = module.manifest();
        if manifest.id.trim().is_empty() {
            return Err(CoreError::InvalidManifest(
                "identifiant de module vide".to_string(),
            ));
        }
        if manifest.api_version != MODULE_API_VERSION {
            return Err(CoreError::InvalidManifest(format!(
                "{} : version d'API {} incompatible avec {}",
                manifest.id, manifest.api_version, MODULE_API_VERSION
            )));
        }
        if self.modules.contains_key(&manifest.id) {
            return Err(CoreError::DuplicateModule(manifest.id.clone()));
        }
        self.modules.insert(manifest.id.clone(), module);
        Ok(())
    }

    pub fn get(&self, module_id: &str) -> Result<Arc<dyn ToolboxModule>, CoreError> {
        self.modules
            .get(module_id)
            .cloned()
            .ok_or_else(|| CoreError::UnknownModule(module_id.to_string()))
    }

    pub fn list(&self) -> Vec<Arc<dyn ToolboxModule>> {
        self.modules.values().cloned().collect()
    }

    pub fn manifests(&self) -> Vec<ModuleManifest> {
        self.modules
            .values()
            .map(|module| module.manifest().clone())
            .collect()
    }
}
