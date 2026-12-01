//! Group membership management.

use sena_core::identity::{GroupId, AgentId, AgentRole};
use sena_core::state::{GroupMember, MemberStatus};
use sena_core::error::CoreError;

/// Membership manager for group.
pub struct MembershipManager {
    // Manages group membership operations
}

impl MembershipManager {
    pub fn new() -> Self {
        Self {}
    }

    /// Validate agent can join group.
    pub fn can_join(&self, agent_id: &AgentId, group_state: &sena_core::state::GroupState, role: AgentRole) -> Result<(), CoreError> {
        // Check if already member
        if group_state.members.iter().any(|m| m.agent_id == *agent_id) {
            return Err(CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent already in group".to_string(),
            });
        }

        // Check group capacity
        if group_state.members.len() >= 8 {
            return Err(CoreError::InvalidInput {
                field: "group_capacity".to_string(),
                reason: "Group is full".to_string(),
            });
        }

        // Check role constraints
        if role == AgentRole::Leader {
            if group_state.leader.is_some() {
                return Err(CoreError::InvalidInput {
                    field: "role".to_string(),
                    reason: "Group already has a leader".to_string(),
                });
            }
        }

        Ok(())
    }

    /// Validate agent can leave group.
    pub fn can_leave(&self, agent_id: &AgentId, group_state: &sena_core::state::GroupState) -> Result<(), CoreError> {
        if !group_state.members.iter().any(|m| m.agent_id == *agent_id) {
            return Err(CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent not in group".to_string(),
            });
        }

        // Leader cannot leave without transferring leadership
        if group_state.leader == Some(*agent_id) && group_state.members.len() > 1 {
            return Err(CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Leader must transfer leadership before leaving".to_string(),
            });
        }

        Ok(())
    }

    /// Get member info.
    pub fn get_member(&self, group_state: &sena_core::state::GroupState, agent_id: &AgentId) -> Option<&GroupMember> {
        group_state.members.iter().find(|m| &m.agent_id == agent_id)
    }

    /// Update member status.
    pub fn update_member_status(
        &self,
        group_state: &mut sena_core::state::GroupState,
        agent_id: &AgentId,
        status: MemberStatus,
    ) -> Result<(), CoreError> {
        if let Some(member) = group_state.members.iter_mut().find(|m| &m.agent_id == agent_id) {
            member.status = status;
            member.last_seen = chrono::Utc::now();
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent not in group".to_string(),
            })
        }
    }

    /// Update member position.
    pub fn update_member_position(
        &self,
        group_state: &mut sena_core::state::GroupState,
        agent_id: &AgentId,
        position: sena_core::event::WorldPosition,
    ) -> Result<(), CoreError> {
        if let Some(member) = group_state.members.iter_mut().find(|m| &m.agent_id == agent_id) {
            member.position = Some(position);
            member.last_seen = chrono::Utc::now();
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent not in group".to_string(),
            })
        }
    }

    /// Update member health.
    pub fn update_member_health(
        &self,
        group_state: &mut sena_core::state::GroupState,
        agent_id: &AgentId,
        health_ratio: f32,
    ) -> Result<(), CoreError> {
        if let Some(member) = group_state.members.iter_mut().find(|m| &m.agent_id == agent_id) {
            member.health_ratio = health_ratio;
            member.last_seen = chrono::Utc::now();
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent not in group".to_string(),
            })
        }
    }

    /// Update member capabilities.
    pub fn update_member_capabilities(
        &self,
        group_state: &mut sena_core::state::GroupState,
        agent_id: &AgentId,
        capabilities: sena_core::capability::CapabilityProfile,
    ) -> Result<(), CoreError> {
        if let Some(member) = group_state.members.iter_mut().find(|m| &m.agent_id == agent_id) {
            member.capabilities = capabilities;
            member.last_seen = chrono::Utc::now();
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent not in group".to_string(),
            })
        }
    }
}

impl Default for MembershipManager {
    fn default() -> Self {
        Self::new()
    }
}