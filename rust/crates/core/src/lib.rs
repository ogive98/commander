#![forbid(unsafe_code)]

pub mod audit;
pub mod error;
pub mod facade;
pub mod plan;
pub mod registry;
pub mod safe_fs;
pub mod storage;
pub mod task;

pub use audit::AuditService;
pub use error::CoreError;
pub use facade::{CoreFacade, StartActionInput};
pub use plan::PlanService;
pub use registry::ModuleRegistry;
pub use safe_fs::{SafeFs, SafeFsError};
pub use storage::{
    AuditEventRecord, NewAuditEvent, NewPlan, Storage, StorageError, StoredPlan, TaskRecord,
};
pub use task::{StartTaskInfo, TaskEvent, TaskEventKind, TaskService};

use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_WORKER_SLOTS: usize = 3;
pub const MAX_WORKER_SLOTS: usize = 4;

pub fn now_unix_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
