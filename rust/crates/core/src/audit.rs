use std::sync::Arc;

use serde_json::Value;

use crate::error::CoreError;
use crate::storage::{AuditEventRecord, NewAuditEvent, Storage};

/// Minimal audit journal. Details must only contain metadata (identifiers,
/// counts, outcomes): never file contents, secrets or credentials.
pub struct AuditService {
    storage: Arc<Storage>,
}

impl AuditService {
    pub fn new(storage: Arc<Storage>) -> Self {
        Self { storage }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &self,
        event_type: &str,
        module_id: Option<&str>,
        action_id: Option<&str>,
        task_id: Option<&str>,
        plan_ref: Option<&str>,
        outcome: &str,
        details: &Value,
    ) -> Result<i64, CoreError> {
        let details_json = serde_json::to_string(details)
            .map_err(|e| CoreError::Serialization(e.to_string()))?;
        self.storage
            .append_audit(&NewAuditEvent {
                event_type: event_type.to_string(),
                module_id: module_id.map(str::to_string),
                action_id: action_id.map(str::to_string),
                task_id: task_id.map(str::to_string),
                plan_ref: plan_ref.map(str::to_string),
                outcome: outcome.to_string(),
                details_json,
            })
            .map_err(CoreError::from)
    }

    pub fn recent(&self, limit: u32) -> Result<Vec<AuditEventRecord>, CoreError> {
        self.storage.recent_audit(limit).map_err(CoreError::from)
    }
}
