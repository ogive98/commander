use std::path::Path;
use std::sync::Arc;

use module_api::PreviewPlan;

use crate::error::CoreError;
use crate::now_unix_millis;
use crate::storage::{NewPlan, Storage, StoredPlan};

const MAX_PREVIEW_PAYLOAD_BYTES: usize = 16 * 1024 * 1024;

/// Stores immutable preview plans. No execute or apply operation exists in the
/// prototype: destructive execution is intentionally absent.
pub struct PlanService {
    storage: Arc<Storage>,
}

impl PlanService {
    pub fn new(storage: Arc<Storage>) -> Self {
        Self { storage }
    }

    pub fn create_preview(
        &self,
        task_id: &str,
        module_id: &str,
        action_id: &str,
        scope_root: &Path,
        preview: &PreviewPlan,
    ) -> Result<StoredPlan, CoreError> {
        let payload_json = serde_json::to_string(&preview.data)
            .map_err(|e| CoreError::Serialization(e.to_string()))?;
        if payload_json.len() > MAX_PREVIEW_PAYLOAD_BYTES {
            return Err(CoreError::Initialization(format!(
                "aperçu trop volumineux ({} octets)",
                payload_json.len()
            )));
        }
        let plan_ref = format!("plan-{}", uuid::Uuid::new_v4());
        let plan = StoredPlan {
            plan_ref,
            task_id: task_id.to_string(),
            module_id: module_id.to_string(),
            action_id: action_id.to_string(),
            kind: "preview".to_string(),
            scope_root: scope_root.to_string_lossy().into_owned(),
            summary: preview.summary.clone(),
            payload_json,
            created_at: now_unix_millis(),
        };
        self.storage.insert_plan(&NewPlan {
            plan_ref: plan.plan_ref.clone(),
            task_id: plan.task_id.clone(),
            module_id: plan.module_id.clone(),
            action_id: plan.action_id.clone(),
            kind: plan.kind.clone(),
            scope_root: plan.scope_root.clone(),
            summary: plan.summary.clone(),
            payload_json: plan.payload_json.clone(),
            created_at: plan.created_at,
        })?;
        Ok(plan)
    }

    pub fn get(&self, plan_ref: &str) -> Result<StoredPlan, CoreError> {
        self.storage
            .get_plan(plan_ref)?
            .ok_or_else(|| CoreError::PlanNotFound(plan_ref.to_string()))
    }
}
