#![forbid(unsafe_code)]

use std::fmt;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

pub const MODULE_API_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleUi {
    pub route: String,
    pub icon: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleAction {
    pub id: String,
    pub label_key: String,
    pub description_key: String,
    pub default_mode: ActionMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutomationAction {
    pub id: String,
    pub title_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleManifest {
    pub id: String,
    pub name_key: String,
    pub version: String,
    pub api_version: u32,
    pub platforms: Vec<String>,
    pub permissions: Vec<Permission>,
    pub cost: ModuleCost,
    pub ui: ModuleUi,
    pub actions: Vec<ModuleAction>,
    #[serde(default)]
    pub automation_actions: Vec<AutomationAction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Permission {
    FsRead,
    FsWriteOutput,
    FsQuarantine,
    ArchiveExtract,
    CryptoUse,
}

impl Permission {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FsRead => "fs-read",
            Self::FsWriteOutput => "fs-write-output",
            Self::FsQuarantine => "fs-quarantine",
            Self::ArchiveExtract => "archive-extract",
            Self::CryptoUse => "crypto-use",
        }
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModuleCost {
    Free,
    Pro,
    Team,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActionMode {
    Preview,
    Execute,
    Simulate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModuleRequest {
    pub action_id: String,
    #[serde(default)]
    pub params: serde_json::Value,
    pub mode: ActionMode,
    #[serde(default)]
    pub plan_ref: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreviewPlan {
    pub summary: String,
    pub data: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ModuleResponse {
    Preview(PreviewPlan),
    Completed {
        summary: String,
        data: serde_json::Value,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FsEntry {
    pub relative_path: String,
    pub name: String,
    pub kind: FsEntryKind,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FsEntryKind {
    File,
    Directory,
}

pub trait FsCapability: Send + Sync {
    fn list_directory(&self, relative_path: &str) -> Result<Vec<FsEntry>, ModuleError>;
    fn open_read(&self, relative_path: &str) -> Result<Box<dyn Read + Send>, ModuleError>;
}

pub type ModuleJob = Box<dyn FnOnce() + Send + 'static>;

pub trait TaskContext: Send + Sync {
    fn cancel_handle(&self) -> CancelHandle;
    fn progress_handle(&self) -> ProgressHandle;
    fn worker_slots(&self) -> usize;
    fn submit(&self, job: ModuleJob) -> Result<(), ModuleError>;
}

#[derive(Debug, Clone, Default)]
pub struct CancelHandle {
    flag: Arc<AtomicBool>,
}

impl CancelHandle {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressUpdate {
    pub stage: String,
    pub fraction: f32,
    pub processed_bytes: u64,
    pub total_bytes: u64,
    pub message: String,
}

#[derive(Clone)]
pub struct ProgressHandle {
    sink: Arc<dyn Fn(ProgressUpdate) + Send + Sync>,
}

impl fmt::Debug for ProgressHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProgressHandle").finish_non_exhaustive()
    }
}

impl ProgressHandle {
    pub fn new(sink: impl Fn(ProgressUpdate) + Send + Sync + 'static) -> Self {
        Self {
            sink: Arc::new(sink),
        }
    }

    pub fn report(&self, update: ProgressUpdate) {
        (self.sink)(update);
    }

    pub fn noop() -> Self {
        Self::new(|_| {})
    }
}

pub struct ModuleContext {
    fs: Option<Arc<dyn FsCapability>>,
    task: Arc<dyn TaskContext>,
}

impl ModuleContext {
    pub fn new(fs: Option<Arc<dyn FsCapability>>, task: Arc<dyn TaskContext>) -> Self {
        Self { fs, task }
    }

    pub fn fs(&self) -> Result<&Arc<dyn FsCapability>, ModuleError> {
        self.fs
            .as_ref()
            .ok_or_else(|| ModuleError::CapabilityNotGranted("fs-read".to_string()))
    }

    pub fn task(&self) -> &Arc<dyn TaskContext> {
        &self.task
    }
}

pub trait ToolboxModule: Send + Sync {
    fn manifest(&self) -> &ModuleManifest;
    fn execute(
        &self,
        request: ModuleRequest,
        ctx: &ModuleContext,
    ) -> Result<ModuleResponse, ModuleError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    Cancelled,
    CapabilityNotGranted(String),
    AccessDenied(String),
    NotFound(String),
    PathRefused(String),
    InvalidRequest(String),
    UnsupportedAction(String),
    ModeNotAllowed(String),
    TaskRejected(String),
    Internal(String),
}

impl fmt::Display for ModuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => write!(f, "tâche annulée"),
            Self::CapabilityNotGranted(name) => write!(f, "capacité non accordée : {name}"),
            Self::AccessDenied(message) => write!(f, "accès refusé : {message}"),
            Self::NotFound(message) => write!(f, "introuvable : {message}"),
            Self::PathRefused(message) => write!(f, "chemin refusé : {message}"),
            Self::InvalidRequest(message) => write!(f, "requête invalide : {message}"),
            Self::UnsupportedAction(message) => {
                write!(f, "action non prise en charge : {message}")
            }
            Self::ModeNotAllowed(message) => write!(f, "mode non pris en charge : {message}"),
            Self::TaskRejected(message) => write!(f, "tâche refusée : {message}"),
            Self::Internal(message) => write!(f, "erreur interne : {message}"),
        }
    }
}

impl std::error::Error for ModuleError {}

impl From<std::io::Error> for ModuleError {
    fn from(value: std::io::Error) -> Self {
        if value.kind() == std::io::ErrorKind::PermissionDenied {
            Self::AccessDenied("permission refusée".to_string())
        } else {
            Self::Internal(format!("entrée/sortie : {}", value.kind()))
        }
    }
}
