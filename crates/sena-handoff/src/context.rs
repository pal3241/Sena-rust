//! Handoff context serialization.

use sena_core::agent::{TaskContext, AgentStateSnapshot, GroupStateSnapshot, EquipmentStateSnapshot};
use sena_core::identity::{AgentId, TaskId, GroupId};
use sena_core::event::WorldPosition;
use sena_core::error::CoreError;
use serde::{Deserialize, Serialize};

/// Handoff context for serialization.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffContext {
    pub task_context: TaskContext,
    pub from_agent_state: AgentStateSnapshot,
    pub group_state: Option<GroupStateSnapshot>,
    pub transfer_reason: String,
    pub urgency: sena_core::event::Urgency,
}

impl HandoffContext {
    /// Serialize to bytes.
    pub fn to_bytes(&self) -> Result<Vec<u8>, CoreError> {
        bincode::serialize(self).map_err(|e| CoreError::SerializationError(e.to_string()))
    }

    /// Deserialize from bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CoreError> {
        bincode::deserialize(bytes).map_err(|e| CoreError::DeserializationError(e.to_string()))
    }

    /// Serialize to JSON.
    pub fn to_json(&self) -> Result<String, CoreError> {
        serde_json::to_string(self).map_err(|e| CoreError::SerializationError(e.to_string()))
    }

    /// Deserialize from JSON.
    pub fn from_json(json: &str) -> Result<Self, CoreError> {
        serde_json::from_str(json).map_err(|e| CoreError::DeserializationError(e.to_string()))
    }

    /// Validate context integrity.
    pub fn validate(&self) -> Result<(), CoreError> {
        // Check task version
        if self.task_context.task_version == 0 {
            return Err(CoreError::InvalidInput {
                field: "task_version".to_string(),
                reason: "Invalid task version".to_string(),
            });
        }

        // Check agent state
        if self.from_agent_state.health < 0.0 || self.from_agent_state.health > self.from_agent_state.max_health {
            return Err(CoreError::InvalidInput {
                field: "agent_health".to_string(),
                reason: "Invalid health value".to_string(),
            });
        }

        Ok(())
    }
}