use std::fs;
use std::path::Path;
use std::sync::Arc;

use module_api::{
    ActionMode, FsCapability, ModuleError, ModuleManifest, ModuleRequest, Permission,
};
use serde_json::Value;

use crate::audit::AuditService;
use crate::error::CoreError;
use crate::plan::PlanService;
use crate::registry::ModuleRegistry;
use crate::safe_fs::SafeFs;
use crate::storage::{AuditEventRecord, Storage, StoredPlan};
use crate::task::{StartTaskInfo, TaskEvent, TaskService};

#[derive(Debug, Clone)]
pub struct StartActionInput {
    pub module_id: String,
    pub action_id: String,
    pub mode: ActionMode,
    pub params: Value,
    pub scope_path: String,
}

/// Application-facing kernel entry point. It owns the storage, the registry,
/// the task service and the audit journal; modules never receive raw storage
/// or filesystem handles.
pub struct CoreFacade {
    registry: ModuleRegistry,
    storage: Arc<Storage>,
    plans: Arc<PlanService>,
    audit: Arc<AuditService>,
    tasks: TaskService,
}

impl CoreFacade {
    pub fn new(
        registry: ModuleRegistry,
        data_dir: &Path,
        worker_slots: usize,
    ) -> Result<Self, CoreError> {
        fs::create_dir_all(data_dir).map_err(|error| {
            CoreError::Initialization(format!(
                "dossier de données inaccessible ({}): {error}",
                data_dir.display()
            ))
        })?;
        let storage = Arc::new(Storage::open(data_dir.join("commander.db"))?);
        let plans = Arc::new(PlanService::new(storage.clone()));
        let audit = Arc::new(AuditService::new(storage.clone()));
        let tasks = TaskService::new(storage.clone(), plans.clone(), audit.clone(), worker_slots)?;
        Ok(Self {
            registry,
            storage,
            plans,
            audit,
            tasks,
        })
    }

    pub fn list_modules(&self) -> Vec<ModuleManifest> {
        self.registry.manifests()
    }

    pub fn start_action(&self, input: StartActionInput) -> Result<StartTaskInfo, CoreError> {
        let module = self.registry.get(&input.module_id)?;
        let manifest = module.manifest().clone();
        if !manifest.actions.iter().any(|action| action.id == input.action_id) {
            return Err(CoreError::UnknownAction {
                module: input.module_id,
                action: input.action_id,
            });
        }
        if input.mode != ActionMode::Preview {
            return Err(CoreError::Module(ModuleError::ModeNotAllowed(format!(
                "mode {} absent du prototype (aperçu uniquement)",
                mode_label(input.mode)
            ))));
        }
        if input.scope_path.trim().is_empty() {
            return Err(CoreError::Module(ModuleError::InvalidRequest(
                "dossier de périmètre vide".to_string(),
            )));
        }

        let safe_fs = SafeFs::new(&input.scope_path)?;
        let scope_root = safe_fs.root().to_path_buf();
        let fs: Option<Arc<dyn FsCapability>> = if manifest.permissions.contains(&Permission::FsRead)
        {
            Some(Arc::new(safe_fs))
        } else {
            None
        };
        let request = ModuleRequest {
            action_id: input.action_id,
            params: input.params,
            mode: input.mode,
            plan_ref: None,
        };
        self.tasks.start(module, request, scope_root, fs)
    }

    pub fn cancel_task(&self, task_id: &str) -> Result<(), CoreError> {
        self.tasks.cancel(task_id)
    }

    pub fn task_events(&self, after_seq: u64) -> Result<Vec<TaskEvent>, CoreError> {
        self.tasks.events_since(after_seq)
    }

    pub fn active_task(&self) -> Result<Option<String>, CoreError> {
        self.tasks.active_task()
    }

    pub fn recent_audit(&self, limit: u32) -> Result<Vec<AuditEventRecord>, CoreError> {
        self.audit.recent(limit)
    }

    pub fn plan(&self, plan_ref: &str) -> Result<StoredPlan, CoreError> {
        self.plans.get(plan_ref)
    }

    pub fn worker_slots(&self) -> usize {
        self.tasks.worker_slots()
    }

    pub fn journal_mode(&self) -> Result<String, CoreError> {
        Ok(self.storage.journal_mode()?)
    }
}

fn mode_label(mode: ActionMode) -> &'static str {
    match mode {
        ActionMode::Preview => "preview",
        ActionMode::Execute => "execute",
        ActionMode::Simulate => "simulate",
    }
}
