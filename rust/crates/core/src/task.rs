use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use module_api::{
    ActionMode, CancelHandle, FsCapability, ModuleContext, ModuleError, ModuleJob, ModuleRequest,
    ModuleResponse, ProgressHandle, ProgressUpdate, TaskContext, ToolboxModule,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::runtime::{Handle, Runtime};
use tokio::sync::Semaphore;

use crate::audit::AuditService;
use crate::error::CoreError;
use crate::now_unix_millis;
use crate::plan::PlanService;
use crate::storage::Storage;

const EVENT_LOG_CAPACITY: usize = 1024;
const PROGRESS_MIN_INTERVAL_MS: u64 = 50;
const AUDIT_ERROR_MAX_CHARS: usize = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskEventKind {
    Progress,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskEvent {
    pub seq: u64,
    pub task_id: String,
    pub kind: TaskEventKind,
    pub at: u64,
    pub progress: Option<ProgressUpdate>,
    pub plan_ref: Option<String>,
    pub summary: Option<String>,
    pub data: Option<Value>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartTaskInfo {
    pub task_id: String,
    pub module_id: String,
    pub action_id: String,
    pub mode: ActionMode,
    pub scope_root: String,
}

struct ActiveTask {
    task_id: String,
    cancel: CancelHandle,
}

struct EventLog {
    next_seq: u64,
    events: VecDeque<TaskEvent>,
}

struct SharedState {
    active: Mutex<Option<ActiveTask>>,
    events: Mutex<EventLog>,
}

impl SharedState {
    fn new() -> Self {
        Self {
            active: Mutex::new(None),
            events: Mutex::new(EventLog {
                next_seq: 0,
                events: VecDeque::with_capacity(EVENT_LOG_CAPACITY),
            }),
        }
    }

    fn push_event(&self, mut event: TaskEvent) -> Option<u64> {
        let mut log = self.events.lock().ok()?;
        log.next_seq += 1;
        event.seq = log.next_seq;
        let seq = event.seq;
        log.events.push_back(event);
        while log.events.len() > EVENT_LOG_CAPACITY {
            log.events.pop_front();
        }
        Some(seq)
    }

    fn release_active(&self, task_id: &str) {
        if let Ok(mut active) = self.active.lock() {
            let is_current = active
                .as_ref()
                .map(|current| current.task_id == task_id)
                .unwrap_or(false);
            if is_current {
                *active = None;
            }
        }
    }
}

struct TaskContextImpl {
    cancel: CancelHandle,
    progress: ProgressHandle,
    worker_slots: usize,
    job_semaphore: Arc<Semaphore>,
    runtime: Handle,
}

impl TaskContext for TaskContextImpl {
    fn cancel_handle(&self) -> CancelHandle {
        self.cancel.clone()
    }

    fn progress_handle(&self) -> ProgressHandle {
        self.progress.clone()
    }

    fn worker_slots(&self) -> usize {
        self.worker_slots
    }

    fn submit(&self, job: ModuleJob) -> Result<(), ModuleError> {
        if self.cancel.is_cancelled() {
            return Err(ModuleError::Cancelled);
        }
        let semaphore = self.job_semaphore.clone();
        let cancel = self.cancel.clone();
        self.runtime.spawn(async move {
            let Ok(permit) = semaphore.acquire_owned().await else {
                return;
            };
            if cancel.is_cancelled() {
                return;
            }
            let _ = tokio::task::spawn_blocking(job).await;
            drop(permit);
        });
        Ok(())
    }
}

/// Runs at most one module task at a time on a bounded Tokio runtime.
/// Module code always executes on a blocking thread with explicit capabilities.
pub struct TaskService {
    runtime: Runtime,
    storage: Arc<Storage>,
    plans: Arc<PlanService>,
    audit: Arc<AuditService>,
    state: Arc<SharedState>,
    worker_slots: usize,
}

impl TaskService {
    pub fn new(
        storage: Arc<Storage>,
        plans: Arc<PlanService>,
        audit: Arc<AuditService>,
        requested_slots: usize,
    ) -> Result<Self, CoreError> {
        let worker_slots = requested_slots.clamp(1, crate::MAX_WORKER_SLOTS);
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .max_blocking_threads(1 + worker_slots)
            .thread_name("commander-task")
            .enable_all()
            .build()
            .map_err(|error| CoreError::Task(format!("runtime indisponible : {error}")))?;
        Ok(Self {
            runtime,
            storage,
            plans,
            audit,
            state: Arc::new(SharedState::new()),
            worker_slots,
        })
    }

    pub fn worker_slots(&self) -> usize {
        self.worker_slots
    }

    pub fn start(
        &self,
        module: Arc<dyn ToolboxModule>,
        request: ModuleRequest,
        scope_root: PathBuf,
        fs: Option<Arc<dyn FsCapability>>,
    ) -> Result<StartTaskInfo, CoreError> {
        let task_id = format!("task-{}", uuid::Uuid::new_v4());
        let module_id = module.manifest().id.clone();
        let action_id = request.action_id.clone();
        let mode = request.mode;
        let cancel = CancelHandle::new();

        {
            let mut active = self
                .state
                .active
                .lock()
                .map_err(|_| CoreError::Task("verrou d'état empoisonné".to_string()))?;
            if let Some(current) = active.as_ref() {
                return Err(CoreError::TaskAlreadyRunning(current.task_id.clone()));
            }
            *active = Some(ActiveTask {
                task_id: task_id.clone(),
                cancel: cancel.clone(),
            });
        }

        if let Err(error) = self.storage.insert_task(&task_id, &module_id, &action_id) {
            self.state.release_active(&task_id);
            return Err(CoreError::Storage(error));
        }

        let start_details = json!({
            "mode": mode_name(mode),
            "worker_slots": self.worker_slots,
        });
        if let Err(error) = self.audit.record(
            "task_started",
            Some(&module_id),
            Some(&action_id),
            Some(&task_id),
            None,
            "running",
            &start_details,
        ) {
            let message = truncate_for_audit(&error.to_string());
            let _ = self
                .storage
                .finish_task(&task_id, "failed", None, Some(&message));
            self.state.release_active(&task_id);
            return Err(error);
        }

        let progress = self.make_progress_handle(&task_id);
        let task_context: Arc<dyn TaskContext> = Arc::new(TaskContextImpl {
            cancel,
            progress,
            worker_slots: self.worker_slots,
            job_semaphore: Arc::new(Semaphore::new(self.worker_slots)),
            runtime: self.runtime.handle().clone(),
        });

        let storage = self.storage.clone();
        let plans = self.plans.clone();
        let audit = self.audit.clone();
        let shared = self.state.clone();
        let task_id_for_job = task_id.clone();
        let module_id_for_job = module_id.clone();
        let action_id_for_job = action_id.clone();
        let scope_for_job = scope_root.clone();

        self.runtime.handle().spawn(async move {
            let execution = tokio::task::spawn_blocking(move || {
                if task_context.cancel_handle().is_cancelled() {
                    return Err(ModuleError::Cancelled);
                }
                let ctx = ModuleContext::new(fs, task_context);
                module.execute(request, &ctx)
            })
            .await
            .unwrap_or_else(|join_error| {
                Err(ModuleError::Internal(format!(
                    "exécution interrompue : {join_error}"
                )))
            });

            finalize_task(
                &storage,
                &plans,
                &audit,
                &shared,
                TaskIdentity {
                    task_id: task_id_for_job,
                    module_id: module_id_for_job,
                    action_id: action_id_for_job,
                    mode,
                    scope_root: scope_for_job,
                },
                execution,
            );
        });

        Ok(StartTaskInfo {
            task_id,
            module_id,
            action_id,
            mode,
            scope_root: scope_root.to_string_lossy().into_owned(),
        })
    }

    pub fn cancel(&self, task_id: &str) -> Result<(), CoreError> {
        let active = self
            .state
            .active
            .lock()
            .map_err(|_| CoreError::Task("verrou d'état empoisonné".to_string()))?;
        match active.as_ref() {
            Some(current) if current.task_id == task_id => {
                current.cancel.cancel();
                Ok(())
            }
            _ => Err(CoreError::TaskNotFound(task_id.to_string())),
        }
    }

    pub fn active_task(&self) -> Result<Option<String>, CoreError> {
        let active = self
            .state
            .active
            .lock()
            .map_err(|_| CoreError::Task("verrou d'état empoisonné".to_string()))?;
        Ok(active.as_ref().map(|current| current.task_id.clone()))
    }

    pub fn events_since(&self, after_seq: u64) -> Result<Vec<TaskEvent>, CoreError> {
        let log = self
            .state
            .events
            .lock()
            .map_err(|_| CoreError::Task("journal d'événements empoisonné".to_string()))?;
        Ok(log
            .events
            .iter()
            .filter(|event| event.seq > after_seq)
            .cloned()
            .collect())
    }

    fn make_progress_handle(&self, task_id: &str) -> ProgressHandle {
        let shared = self.state.clone();
        let task_id = task_id.to_string();
        let last_emit = Arc::new(AtomicU64::new(0));
        ProgressHandle::new(move |update: ProgressUpdate| {
            let now = now_unix_millis();
            let previous = last_emit.load(Ordering::Relaxed);
            let is_final = update.fraction >= 1.0;
            if !is_final && now.saturating_sub(previous) < PROGRESS_MIN_INTERVAL_MS {
                return;
            }
            if last_emit
                .compare_exchange(previous, now, Ordering::Relaxed, Ordering::Relaxed)
                .is_err()
                && !is_final
            {
                return;
            }
            last_emit.store(now, Ordering::Relaxed);
            shared.push_event(TaskEvent {
                seq: 0,
                task_id: task_id.clone(),
                kind: TaskEventKind::Progress,
                at: now,
                progress: Some(update),
                plan_ref: None,
                summary: None,
                data: None,
                error: None,
            });
        })
    }
}

struct TaskIdentity {
    task_id: String,
    module_id: String,
    action_id: String,
    mode: ActionMode,
    scope_root: PathBuf,
}

enum TaskOutcome {
    Completed {
        plan_ref: Option<String>,
        summary: String,
        data: Value,
    },
    Cancelled,
    Failed(String),
}

fn finalize_task(
    storage: &Storage,
    plans: &PlanService,
    audit: &AuditService,
    shared: &SharedState,
    identity: TaskIdentity,
    execution: Result<ModuleResponse, ModuleError>,
) {
    let mut outcome = match execution {
        Ok(ModuleResponse::Preview(preview)) => {
            match plans.create_preview(
                &identity.task_id,
                &identity.module_id,
                &identity.action_id,
                &identity.scope_root,
                &preview,
            ) {
                Ok(plan) => TaskOutcome::Completed {
                    plan_ref: Some(plan.plan_ref),
                    summary: preview.summary,
                    data: preview.data,
                },
                Err(error) => {
                    TaskOutcome::Failed(format!("persistance de l'aperçu impossible : {error}"))
                }
            }
        }
        Ok(ModuleResponse::Completed { summary, data }) => TaskOutcome::Completed {
            plan_ref: None,
            summary,
            data,
        },
        Err(ModuleError::Cancelled) => TaskOutcome::Cancelled,
        Err(error) => TaskOutcome::Failed(error.to_string()),
    };

    if let Err(error) = record_outcome_audit(audit, &identity, &outcome) {
        outcome = TaskOutcome::Failed(format!("journal d'audit indisponible : {error}"));
    }

    let (status, plan_ref, error_text) = match &outcome {
        TaskOutcome::Completed { plan_ref, .. } => ("completed", plan_ref.clone(), None),
        TaskOutcome::Cancelled => ("cancelled", None, None),
        TaskOutcome::Failed(message) => {
            ("failed", None, Some(truncate_for_audit(message)))
        }
    };
    if let Err(error) = storage.finish_task(
        &identity.task_id,
        status,
        plan_ref.as_deref(),
        error_text.as_deref(),
    ) {
        outcome = TaskOutcome::Failed(format!(
            "écriture de l'état de tâche impossible : {error}"
        ));
    }

    shared.release_active(&identity.task_id);

    let now = now_unix_millis();
    let event = match outcome {
        TaskOutcome::Completed {
            plan_ref,
            summary,
            data,
        } => TaskEvent {
            seq: 0,
            task_id: identity.task_id,
            kind: TaskEventKind::Completed,
            at: now,
            progress: None,
            plan_ref,
            summary: Some(summary),
            data: Some(data),
            error: None,
        },
        TaskOutcome::Cancelled => TaskEvent {
            seq: 0,
            task_id: identity.task_id,
            kind: TaskEventKind::Cancelled,
            at: now,
            progress: None,
            plan_ref: None,
            summary: None,
            data: None,
            error: None,
        },
        TaskOutcome::Failed(message) => TaskEvent {
            seq: 0,
            task_id: identity.task_id,
            kind: TaskEventKind::Failed,
            at: now,
            progress: None,
            plan_ref: None,
            summary: None,
            data: None,
            error: Some(message),
        },
    };
    shared.push_event(event);
}

fn record_outcome_audit(
    audit: &AuditService,
    identity: &TaskIdentity,
    outcome: &TaskOutcome,
) -> Result<(), CoreError> {
    match outcome {
        TaskOutcome::Completed { plan_ref, .. } => {
            let details = json!({ "mode": mode_name(identity.mode) });
            audit.record(
                "task_completed",
                Some(&identity.module_id),
                Some(&identity.action_id),
                Some(&identity.task_id),
                plan_ref.as_deref(),
                "completed",
                &details,
            )?;
        }
        TaskOutcome::Cancelled => {
            let details = json!({ "mode": mode_name(identity.mode) });
            audit.record(
                "task_cancelled",
                Some(&identity.module_id),
                Some(&identity.action_id),
                Some(&identity.task_id),
                None,
                "cancelled",
                &details,
            )?;
        }
        TaskOutcome::Failed(message) => {
            let details = json!({
                "mode": mode_name(identity.mode),
                "error": truncate_for_audit(message),
            });
            audit.record(
                "task_failed",
                Some(&identity.module_id),
                Some(&identity.action_id),
                Some(&identity.task_id),
                None,
                "failed",
                &details,
            )?;
        }
    }
    Ok(())
}

fn mode_name(mode: ActionMode) -> &'static str {
    match mode {
        ActionMode::Preview => "preview",
        ActionMode::Execute => "execute",
        ActionMode::Simulate => "simulate",
    }
}

fn truncate_for_audit(message: &str) -> String {
    if message.chars().count() <= AUDIT_ERROR_MAX_CHARS {
        return message.to_string();
    }
    let mut truncated: String = message.chars().take(AUDIT_ERROR_MAX_CHARS).collect();
    truncated.push('…');
    truncated
}
