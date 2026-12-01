//! Handoff request management.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{HandoffId, AgentId, TaskId, GroupId};
use sena_core::state::AgentLocalState;
use sena_core::event::Urgency;
use sena_core::error::CoreError;

/// Handoff request manager.
pub struct HandoffManager {
    handoffs: Arc<RwLock<HashMap<HandoffId, HandoffEntry>>>,
    agent_handoffs: Arc<RwLock<HashMap<AgentId, Vec<HandoffId>>>>,
    config: HandoffConfig,
}

/// Handoff configuration.
#[derive(Debug, Clone)]
pub struct HandoffConfig {
    pub timeout_secs: u64,
    pub max_concurrent: usize,
}

impl Default for HandoffConfig {
    fn default() -> Self {
        Self {
            timeout_secs: 30,
            max_concurrent: 3,
        }
    }
}

/// Handoff entry.
#[derive(Debug, Clone)]
struct HandoffEntry {
    request: sena_core::event::HandoffRequest,
    status: HandoffStatus,
    context: Option<HandoffContextData>,
}

/// Handoff context data.
#[derive(Debug, Clone)]
struct HandoffContextData {
    task_context: sena_core::agent::TaskContext,
    from_agent_state: sena_core::agent::AgentStateSnapshot,
    group_state: Option<sena_core::agent::GroupStateSnapshot>,
}

/// Handoff status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandoffStatus {
    Created,
    Offered,
    Accepted,
    Transferred,
    Completed,
    Rejected,
    Expired,
    Cancelled,
    Failed,
    Rollback,
}

impl HandoffManager {
    pub fn new(config: HandoffConfig) -> Self {
        Self {
            handoffs: Arc::new(RwLock::new(HashMap::new())),
            agent_handoffs: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    /// Create a handoff request.
    pub fn create_handoff(
        &self,
        task_id: TaskId,
        from_agent: sena_core::identity::AgentId,
        to_agent: Option<sena_core::identity::AgentId>,
        reason: String,
        context: sena_core::agent::HandoffContext,
        urgency: Urgency,
    ) -> Result<sena_core::identity::HandoffId, CoreError> {
        let handoff_id = sena_core::identity::HandoffId::new();
        let request = sena_core::event::HandoffRequest {
            handoff_id,
            task_id,
            from_agent,
            to_agent,
            task_version: context.task_context.task_version,
            context: context.clone(),
            status: sena_core::event::HandoffStatus::Created,
            created_at: chrono::Utc::now(),
        };

        let entry = HandoffEntry {
            request: request.clone(),
            status: HandoffStatus::Created,
            context: Some(HandoffContextData {
                task_context: context.task_context,
                from_agent_state: context.from_agent_state,
                group_state: context.group_state,
            }),
        };

        self.handoffs.write().insert(handoff_id, entry);
        self.agent_handoffs.write().entry(from_agent).or_default().push(handoff_id);

        Ok(handoff_id)
    }

    /// Offer handoff to target agent.
    pub fn offer_handoff(&self, handoff_id: &sena_core::identity::HandoffId, to_agent: sena_core::identity::AgentId) -> Result<(), CoreError> {
        let mut handoffs = self.handoffs.write();
        let entry = handoffs.get_mut(handoff_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "handoff_id".to_string(),
                reason: "Handoff not found".to_string(),
            })?;

        entry.request.to_agent = Some(to_agent);
        entry.request.status = sena_core::event::HandoffStatus::Offered;
        entry.status = HandoffStatus::Offered;

        Ok(())
    }

    /// Accept handoff.
    pub fn accept_handoff(&self, handoff_id: &sena_core::identity::HandoffId, to_agent: sena_core::identity::AgentId) -> Result<(), CoreError> {
        let mut handoffs = self.handoffs.write();
        let entry = handoffs.get_mut(handoff_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "handoff_id".to_string(),
                reason: "Handoff not found".to_string(),
            })?;

        if entry.request.to_agent != Some(to_agent) {
            return Err(CoreError::InvalidInput {
                field: "to_agent".to_string(),
                reason: "Handoff not offered to this agent".to_string(),
            });
        }

        entry.request.status = sena_core::event::HandoffStatus::Accepted;
        entry.status = HandoffStatus::Accepted;

        Ok(())
    }

    /// Reject handoff.
    pub fn reject_handoff(&self, handoff_id: &sena_core::identity::HandoffId, to_agent: sena_core::identity::AgentId, reason: String) -> Result<(), CoreError> {
        let mut handoffs = self.handoffs.write();
        let entry = handoffs.get_mut(handoff_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "handoff_id".to_string(),
                reason: "Handoff not found".to_string(),
            })?;

        if entry.request.to_agent != Some(to_agent) {
            return Err(CoreError::InvalidInput {
                field: "to_agent".to_string(),
                reason: "Handoff not offered to this agent".to_string(),
            });
        }

        entry.request.status = sena_core::event::HandoffStatus::Rejected;
        entry.status = HandoffStatus::Rejected;

        Ok(())
    }

    /// Complete handoff.
    pub fn complete_handoff(&self, handoff_id: &sena_core::identity::HandoffId) -> Result<(), CoreError> {
        let mut handoffs = self.handoffs.write();
        let entry = handoffs.get_mut(handoff_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "handoff_id".to_string(),
                reason: "Handoff not found".to_string(),
            })?;

        entry.request.status = sena_core::event::HandoffStatus::Completed;
        entry.status = HandoffStatus::Completed;

        Ok(())
    }

    /// Get handoff status.
    pub fn get_status(&self, handoff_id: &sena_core::identity::HandoffId) -> Option<HandoffStatus> {
        self.handoffs.read().get(handoff_id).map(|e| e.status)
    }

    /// Get handoff request.
    pub fn get_request(&self, handoff_id: &sena_core::identity::HandoffId) -> Option<sena_core::event::HandoffRequest> {
        self.handoffs.read().get(handoff_id).map(|e| e.request.clone())
    }

    /// Get pending handoffs for agent.
    pub fn get_agent_handoffs(&self, agent_id: &sena_core::identity::AgentId) -> Vec<sena_core::identity::HandoffId> {
        self.agent_handoffs.read().get(agent_id).cloned().unwrap_or_default()
    }

    /// Expire old handoffs.
    pub fn expire_old(&self) -> Vec<sena_core::identity::HandoffId> {
        let now = chrono::Utc::now();
        let timeout = chrono::Duration::seconds(self.config.timeout_secs as i64);
        let mut expired = Vec::new();

        let mut handoffs = self.handoffs.write();
        let expired_ids: Vec<_> = handoffs.iter()
            .filter(|(_, e)| {
                e.request.created_at + timeout < now &&
                matches!(e.status, HandoffStatus::Created | HandoffStatus::Offered)
            })
            .map(|(id, _)| *id)
            .collect();

        for id in &expired_ids {
            if let Some(entry) = handoffs.get_mut(id) {
                entry.request.status = sena_core::event::HandoffStatus::Expired;
                entry.status = HandoffStatus::Expired;
            }
        }

        expired_ids.into_iter().cloned().collect()
    }
}

impl Default for HandoffManager {
    fn default() -> Self {
        Self::new(HandoffConfig::default())
    }
}

use std::collections::HashMap;