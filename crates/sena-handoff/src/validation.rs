//! Handoff validation.

use sena_core::identity::{HandoffId, TaskId, AgentId};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;

/// Handoff validator.
pub struct HandoffValidator {
    // Validates handoff requests and transfers
}

impl HandoffValidator {
    pub fn new() -> Self {
        Self {}
    }

    /// Validate handoff request.
    pub fn validate_request(
        &self,
        task_id: &TaskId,
        from_agent: &AgentId,
        to_agent: Option<&sena_core::identity::AgentId>,
        reason: &str,
        context: &sena_core::agent::HandoffContext,
    ) -> Result<(), CoreError> {
        // Validate reason
        if reason.trim().is_empty() {
            return Err(CoreError::InvalidInput {
                field: "reason".to_string(),
                reason: "Handoff reason cannot be empty".to_string(),
            });
        }

        // Validate task version
        if context.task_context.task_version == 0 {
            return Err(CoreError::InvalidInput {
                field: "task_version".to_string(),
                reason: "Invalid task version".to_string(),
            });
        }

        // Validate target agent if specified
        if let Some(target) = to_agent {
            if target == from_agent {
                return Err(CoreError::InvalidInput {
                    field: "to_agent".to_string(),
                    reason: "Cannot handoff to self".to_string(),
                });
            }
        }

        Ok(())
    }

    /// Validate handoff acceptance.
    pub fn validate_acceptance(
        &self,
        handoff_id: &HandoffId,
        to_agent: &AgentId,
        to_state: &AgentLocalState,
    ) -> Result<(), CoreError> {
        // Check agent is alive
        if !to_state.is_alive() {
            return Err(CoreError::InvalidInput {
                field: "to_agent".to_string(),
                reason: "Agent is not alive".to_string(),
            });
        }

        // Check agent is not in emergency
        if matches!(to_state.status, sena_core::identity::AgentStatus::Emergency) {
            return Err(CoreError::InvalidInput {
                field: "to_agent".to_string(),
                reason: "Agent is in emergency state".to_string(),
            });
        }

        Ok(())
    }

    /// Validate handoff context.
    pub fn validate_context(&self, context: &sena_core::agent::HandoffContext) -> Result<(), CoreError> {
        // Validate task context
        if context.task_context.task_version == 0 {
            return Err(CoreError::InvalidInput {
                field: "task_version".to_string(),
                reason: "Task version must be > 0".to_string(),
            });
        }

        if context.task_context.progress < 0.0 || context.task_context.progress > 1.0 {
            return Err(CoreError::InvalidInput {
                field: "progress".to_string(),
                reason: "Progress must be between 0.0 and 1.0".to_string(),
            });
        }

        // Validate agent state snapshot
        if context.from_agent_state.health < 0.0 {
            return Err(CoreError::InvalidInput {
                field: "health".to_string(),
                reason: "Invalid health value".to_string(),
            });
        }

        Ok(())
    }
}

impl Default for HandoffValidator {
    fn default() -> Self {
        Self::new()
    }
}