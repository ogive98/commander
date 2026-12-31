use std::fmt;

use crate::safe_fs::SafeFsError;
use crate::storage::StorageError;
use module_api::ModuleError;

#[derive(Debug)]
pub enum CoreError {
    Module(ModuleError),
    DuplicateModule(String),
    UnknownModule(String),
    UnknownAction { module: String, action: String },
    InvalidManifest(String),
    TaskAlreadyRunning(String),
    TaskNotFound(String),
    PlanNotFound(String),
    Storage(StorageError),
    SafeFs(SafeFsError),
    Serialization(String),
    Initialization(String),
    Task(String),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Module(error) => write!(f, "{error}"),
            Self::DuplicateModule(id) => write!(f, "module déjà enregistré : {id}"),
            Self::UnknownModule(id) => write!(f, "module inconnu : {id}"),
            Self::UnknownAction { module, action } => {
                write!(f, "action inconnue : {module}/{action}")
            }
            Self::InvalidManifest(message) => write!(f, "manifeste invalide : {message}"),
            Self::TaskAlreadyRunning(id) => write!(f, "tâche déjà en cours : {id}"),
            Self::TaskNotFound(id) => write!(f, "tâche inconnue : {id}"),
            Self::PlanNotFound(id) => write!(f, "plan inconnu : {id}"),
            Self::Storage(error) => write!(f, "stockage : {error}"),
            Self::SafeFs(error) => write!(f, "chemin refusé : {error}"),
            Self::Serialization(message) => write!(f, "sérialisation : {message}"),
            Self::Initialization(message) => write!(f, "initialisation : {message}"),
            Self::Task(message) => write!(f, "tâche : {message}"),
        }
    }
}

impl std::error::Error for CoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Module(error) => Some(error),
            Self::Storage(error) => Some(error),
            Self::SafeFs(error) => Some(error),
            _ => None,
        }
    }
}

impl From<ModuleError> for CoreError {
    fn from(value: ModuleError) -> Self {
        Self::Module(value)
    }
}

impl From<StorageError> for CoreError {
    fn from(value: StorageError) -> Self {
        Self::Storage(value)
    }
}

impl From<SafeFsError> for CoreError {
    fn from(value: SafeFsError) -> Self {
        Self::SafeFs(value)
    }
}
