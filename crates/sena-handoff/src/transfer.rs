//! Handoff transfer execution.

use sena_core::identity::{HandoffId, TaskId, AgentId, GroupId};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_core::agent::HandoffContext;

/// Handoff transfer executor.
pub struct HandoffTransfer {
    // Executes task ownership transfer
}

impl HandoffTransfer {
    pub fn new() -> Self {
        Self {}
    }

    /// Execute task ownership transfer.
    pub async fn execute_transfer(
        &self,
        handoff_id: &HandoffId,
        task_id: &TaskId,
        from_agent: AgentId,
        to_agent: AgentId,
        context: &HandoffContext,
        from_state: &AgentLocalState,
        to_state: &mut AgentLocalState,
    ) -> Result<TransferResult, sena_core::error::CoreError> {
        // Validate transfer
        self.validate_transfer(&from_state, &to_state, context)?;

        // Update task ownership (would use task system)
        // task_system.transfer_ownership(task_id, to_agent)?;

        // Update agent states
        // from_state.current_task = None;
        to_state.current_task = Some(*task_id);
        to_state.task_progress = context.task_context.progress;

        // Transfer inventory items if specified
        // self.transfer_items(&from_state, &to_state, context)?;

        Ok(TransferResult {
            handoff_id: *handoff_id,
            task_id: *task_id,
            from_agent,
            to_agent,
            success: true,
            transferred_at: chrono::Utc::now(),
            context_transferred: true,
        })
    }

    fn validate_transfer(
        &self,
        from_state: &AgentLocalState,
        to_state: &AgentLocalState,
        context: &HandoffContext,
    ) -> Result<(), sena_core::error::CoreError> {
        // Check from_agent owns task
        if from_state.current_task != context.task_context.current_task_id {
            return Err(sena_core::error::CoreError::InvalidInput {
                field: "task_ownership".to_string(),
                reason: "From agent does not own task".to_string(),
            });
        }

        // Check to_agent is capable
        for cap in &context.task_context.required_capabilities {
            if !to_state.capabilities.has(cap) {
                return Err(sena_core::error::CoreError::InsufficientCapability {
                    capability: format!("{:?}", cap),
                    required: 10,
                    actual: 0,
                });
            }
        }

        // Check to_agent is alive
        if !to_state.is_alive() {
            return Err(sena_core::error::CoreError::InvalidInput {
                field: "to_agent".to_string(),
                reason: "Target agent is not alive".to_string(),
            });
        }

        // Check task version matches
        // Would check against task system

        Ok(())
    }
}

/// Transfer result.
#[derive(Debug, Clone)]
pub struct TransferResult {
    pub handoff_id: HandoffId,
    pub task_id: TaskId,
    pub from_agent: sena_core::identity::AgentId,
    pub to_agent: sena_core::identity::AgentId,
    pub success: bool,
    pub transferred_at: chrono::DateTime<chrono::Utc>,
    pub context_transferred: bool,
}

impl Default for HandoffTransfer {
    fn default() -> Self {
        Self::new()
    }
}