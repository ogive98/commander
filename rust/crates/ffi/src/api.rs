//! Application-facing FFI surface. Only validated DTOs and kernel calls are
//! exposed to Flutter; modules, raw filesystem handles and storage never cross
//! this boundary.

use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

use anyhow::{anyhow, Result};
use commander_core::{
    CoreError, CoreFacade, StartActionInput, TaskEvent, TaskEventKind, DEFAULT_WORKER_SLOTS,
};
use module_api::{ActionMode, ModuleCost, ModuleManifest};
use serde_json::Value;

static FACADE: OnceLock<Mutex<Option<Arc<CoreFacade>>>> = OnceLock::new();

fn facade_cell() -> &'static Mutex<Option<Arc<CoreFacade>>> {
    FACADE.get_or_init(|| Mutex::new(None))
}

fn facade() -> Result<Arc<CoreFacade>> {
    facade_cell()
        .lock()
        .map_err(|_| anyhow!("état applicatif verrouillé"))?
        .clone()
        .ok_or_else(|| anyhow!("noyau non initialisé (bootstrap requis)"))
}

fn core_error(error: CoreError) -> anyhow::Error {
    anyhow!(error.to_string())
}

#[derive(Debug, Clone)]
pub struct ModuleActionDto {
    pub id: String,
    pub label_key: String,
    pub description_key: String,
    pub mode: String,
}

#[derive(Debug, Clone)]
pub struct ModuleDto {
    pub id: String,
    pub name_key: String,
    pub version: String,
    pub api_version: u32,
    pub permissions: Vec<String>,
    pub cost: String,
    pub route: String,
    pub icon: String,
    pub actions: Vec<ModuleActionDto>,
}

#[derive(Debug, Clone)]
pub struct StartTaskDto {
    pub task_id: String,
    pub module_id: String,
    pub action_id: String,
    pub mode: String,
    pub scope_root: String,
}

#[derive(Debug, Clone)]
pub struct TaskEventDto {
    pub seq: u64,
    pub task_id: String,
    pub kind: String,
    pub at: u64,
    pub stage: Option<String>,
    pub fraction: Option<f64>,
    pub processed_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub message: Option<String>,
    pub plan_ref: Option<String>,
    pub summary: Option<String>,
    pub data_json: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AuditEventDto {
    pub id: i64,
    pub at: u64,
    pub event_type: String,
    pub module_id: Option<String>,
    pub action_id: Option<String>,
    pub task_id: Option<String>,
    pub plan_ref: Option<String>,
    pub outcome: String,
}

#[derive(Debug, Clone)]
pub struct UpdateStatusDto {
    pub status: String,
    pub message: String,
}

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}

pub fn default_data_dir() -> Result<String> {
    platform_windows::app_data_dir()
        .map(|path| path.to_string_lossy().into_owned())
        .map_err(|error| anyhow!(error.to_string()))
}

pub fn bootstrap(data_dir: String) -> Result<Vec<ModuleDto>> {
    if data_dir.trim().is_empty() {
        return Err(anyhow!("dossier de données vide"));
    }
    let registry = registry::build_registry().map_err(core_error)?;
    let facade = CoreFacade::new(registry, Path::new(&data_dir), DEFAULT_WORKER_SLOTS)
        .map_err(core_error)?;
    let modules = facade.list_modules().iter().map(module_to_dto).collect();
    *facade_cell()
        .lock()
        .map_err(|_| anyhow!("état applicatif verrouillé"))? = Some(Arc::new(facade));
    Ok(modules)
}

pub fn list_modules() -> Result<Vec<ModuleDto>> {
    let facade = facade()?;
    Ok(facade
        .list_modules()
        .iter()
        .map(module_to_dto)
        .collect::<Vec<_>>())
}

pub fn pick_folder(title: Option<String>) -> Option<String> {
    platform_windows::pick_folder(title.as_deref())
}

pub fn start_action(
    module_id: String,
    action_id: String,
    scope_path: String,
    params_json: Option<String>,
) -> Result<StartTaskDto> {
    let facade = facade()?;
    let params = match params_json {
        Some(text) if !text.trim().is_empty() => serde_json::from_str::<Value>(&text)
            .map_err(|error| anyhow!("paramètres JSON invalides : {error}"))?,
        _ => Value::Null,
    };
    let info = facade
        .start_action(StartActionInput {
            module_id,
            action_id,
            mode: ActionMode::Preview,
            params,
            scope_path,
        })
        .map_err(core_error)?;
    Ok(StartTaskDto {
        task_id: info.task_id,
        module_id: info.module_id,
        action_id: info.action_id,
        mode: mode_name(info.mode).to_string(),
        scope_root: info.scope_root,
    })
}

pub fn cancel_task(task_id: String) -> Result<()> {
    facade()?.cancel_task(&task_id).map_err(core_error)
}

pub fn task_events(after_seq: u64) -> Result<Vec<TaskEventDto>> {
    let facade = facade()?;
    let events = facade.task_events(after_seq).map_err(core_error)?;
    Ok(events.into_iter().map(event_to_dto).collect())
}

pub fn recent_audit(limit: u32) -> Result<Vec<AuditEventDto>> {
    let facade = facade()?;
    let events = facade.recent_audit(limit).map_err(core_error)?;
    Ok(events
        .into_iter()
        .map(|event| AuditEventDto {
            id: event.id,
            at: event.at,
            event_type: event.event_type,
            module_id: event.module_id,
            action_id: event.action_id,
            task_id: event.task_id,
            plan_ref: event.plan_ref,
            outcome: event.outcome,
        })
        .collect())
}

pub fn update_check() -> UpdateStatusDto {
    UpdateStatusDto {
        status: "not_implemented".to_string(),
        message: "Vérification de mise à jour : non implémentée dans le prototype.".to_string(),
    }
}

fn module_to_dto(manifest: &ModuleManifest) -> ModuleDto {
    ModuleDto {
        id: manifest.id.clone(),
        name_key: manifest.name_key.clone(),
        version: manifest.version.clone(),
        api_version: manifest.api_version,
        permissions: manifest
            .permissions
            .iter()
            .map(|permission| permission.as_str().to_string())
            .collect(),
        cost: match manifest.cost {
            ModuleCost::Free => "free",
            ModuleCost::Pro => "pro",
            ModuleCost::Team => "team",
        }
        .to_string(),
        route: manifest.ui.route.clone(),
        icon: manifest.ui.icon.clone(),
        actions: manifest
            .actions
            .iter()
            .map(|action| ModuleActionDto {
                id: action.id.clone(),
                label_key: action.label_key.clone(),
                description_key: action.description_key.clone(),
                mode: mode_name(action.default_mode).to_string(),
            })
            .collect(),
    }
}

fn event_to_dto(event: TaskEvent) -> TaskEventDto {
    let (stage, fraction, processed_bytes, total_bytes, message) = match event.progress {
        Some(progress) => (
            Some(progress.stage),
            Some(progress.fraction as f64),
            Some(progress.processed_bytes),
            Some(progress.total_bytes),
            Some(progress.message),
        ),
        None => (None, None, None, None, None),
    };
    TaskEventDto {
        seq: event.seq,
        task_id: event.task_id,
        kind: match event.kind {
            TaskEventKind::Progress => "progress",
            TaskEventKind::Completed => "completed",
            TaskEventKind::Cancelled => "cancelled",
            TaskEventKind::Failed => "failed",
        }
        .to_string(),
        at: event.at,
        stage,
        fraction,
        processed_bytes,
        total_bytes,
        message,
        plan_ref: event.plan_ref,
        summary: event.summary,
        data_json: event.data.map(|data| data.to_string()),
        error: event.error,
    }
}

fn mode_name(mode: ActionMode) -> &'static str {
    match mode {
        ActionMode::Preview => "preview",
        ActionMode::Execute => "execute",
        ActionMode::Simulate => "simulate",
    }
}
