//! Task ownership management.

use sena_core::identity::{TaskId, TaskOwner, AgentId, GroupId};
use sena_core::state::GroupTaskState;
use sena_core::error::CoreError;

/// Task ownership manager.
pub struct OwnershipManager {
    // Manages task ownership
}

impl OwnershipManager {
    pub fn new() -> Self {
        Self {}
    }

    /// Transfer task ownership.
    pub fn transfer_ownership(
        &self,
        task: &mut GroupTaskState,
        new_owner: TaskOwner,
        agent_id: Option<AgentId>,
    ) -> Result<(), CoreError> {
        // Validate transfer
        match (&task.owner, &new_owner) {
            (sena_core::identity::TaskOwner::Individual(from), sena_core::identity::TaskOwner::Individual(to)) => {
                // Agent to agent transfer
                if from == to {
                    return Err(CoreError::InvalidInput {
                        field: "owner".to_string(),
                        reason: "Cannot transfer to same owner".to_string(),
                    });
                }
            }
            (sena_core::identity::TaskOwner::Individual(_), sena_core::identity::TaskOwner::Group(_)) => {
                // Agent to group
            }
            (sena_core::identity::TaskOwner::Group(_), sena_core::identity::TaskOwner::Individual(_)) => {
                // Group to agent
            }
            (sena_core::identity::TaskOwner::Group(_), sena_core::identity::TaskOwner::Group(_)) => {
                // Group to group
            }
            (sena_core::identity::TaskOwner::Hive, _) | (_, sena_core::identity::TaskOwner::Hive) => {
                // Hive transfers
            }
            _ => return Err(CoreError::InvalidInput {
                field: "owner".to_string(),
                reason: "Invalid ownership transfer".to_string(),
            }),
        }

        task.owner = new_owner;
        task.assigned_agent = agent_id;
        task.version += 1;
        task.updated_at = chrono::Utc::now();

        if task.status == sena_core::identity::TaskStatus::Available {
            task.status = sena_core::identity::TaskStatus::Assigned;
            task.assigned_at = Some(chrono::Utc::now());
        }

        Ok(())
    }

    /// Claim ownership (agent takes unassigned task).
    pub fn claim_ownership(
        &self,
        task: &mut GroupTaskState,
        agent_id: AgentId,
    ) -> Result<(), CoreError> {
        if task.owner != TaskOwner::Group(task.group_id.unwrap_or_else(|| panic!("Task must belong to group"))) {
            return Err(CoreError::InvalidInput {
                field: "owner".to_string(),
                reason: "Task is not claimable".to_string(),
            });
        }

        task.owner = TaskOwner::Individual(agent_id);
        task.assigned_agent = Some(agent_id);
        task.status = sena_core::identity::TaskStatus::Assigned;
        task.assigned_at = Some(chrono::Utc::now());
        task.version += 1;
        task.updated_at = chrono::Utc::now();

        Ok(())
    }

    /// Release ownership (agent gives up task).
    pub fn release_ownership(
        &self,
        task: &mut GroupTaskState,
        agent_id: AgentId,
    ) -> Result<(), CoreError> {
        if task.owner != TaskOwner::Individual(agent_id) {
            return Err(CoreError::InvalidInput {
                field: "owner".to_string(),
                reason: "Agent does not own this task".to_string(),
            });
        }

        // Return to group ownership
        task.owner = TaskOwner::Group(task.group_id.unwrap_or_else(|| panic!("Task must belong to group")));
        task.assigned_agent = None;
        task.status = sena_core::identity::TaskStatus::Available;
        task.assigned_at = None;
        task.version += 1;
        task.updated_at = chrono::Utc::now();

        Ok(())
    }

    /// Check if agent owns task.
    pub fn is_owner(&self, task: &GroupTaskState, agent_id: &AgentId) -> bool {
        matches!(&task.owner, TaskOwner::Individual(id) if id == agent_id)
    }

    /// Get current owner.
    pub fn get_owner(&self, task: &GroupTaskState) -> &TaskOwner {
        &task.owner
    }
}

impl Default for OwnershipManager {
    fn default() -> Self {
        Self::new()
    }
}