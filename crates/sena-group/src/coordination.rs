//! Group coordination.

use sena_core::identity::{GroupId, AgentId, TaskId, Priority};
use sena_core::state::{GroupState, GroupMember, MemberStatus};
use sena_core::error::CoreError;

/// Group coordination manager.
pub struct CoordinationManager {
    // Coordinates group activities
}

impl CoordinationManager {
    pub fn new() -> Self {
        Self {}
    }

    /// Find best agent for a task within group.
    pub fn find_best_agent(
        &self,
        group_state: &GroupState,
        required_capabilities: &[sena_core::capability::Capability],
    ) -> Option<AgentId> {
        group_state.members
            .iter()
            .filter(|m| m.status == MemberStatus::Active)
            .filter(|m| required_capabilities.iter().all(|c| m.capabilities.has(c)))
            .max_by(|a, b| {
                let score_a = a.capabilities.category_proficiency(sena_core::capability::CapabilityCategory::Gathering).0 as f32;
                let score_b = b.capabilities.category_proficiency(sena_core::capability::CapabilityCategory::Gathering).0 as f32;
                score_a.partial_cmp(&score_b).unwrap()
            })
            .map(|m| m.agent_id)
    }

    /// Check if group can handle a task.
    pub fn can_handle_task(
        &self,
        group_state: &GroupState,
        required_capabilities: &[sena_core::capability::Capability],
        min_agents: usize,
    ) -> bool {
        let capable_agents = group_state.members
            .iter()
            .filter(|m| m.status == MemberStatus::Active)
            .filter(|m| required_capabilities.iter().all(|c| m.capabilities.has(c)))
            .count();

        capable_agents >= min_agents
    }

    /// Get group capacity for task type.
    pub fn get_task_capacity(
        &self,
        group_state: &GroupState,
        capability: sena_core::capability::Capability,
    ) -> usize {
        group_state.members
            .iter()
            .filter(|m| m.status == MemberStatus::Active)
            .filter(|m| m.capabilities.has(&capability))
            .count()
    }

    /// Suggest role assignment for task.
    pub fn suggest_roles(
        &self,
        group_state: &GroupState,
        task_type: &str,
    ) -> Vec<(AgentId, sena_core::identity::AgentRole)> {
        let mut suggestions = Vec::new();

        for member in &group_state.members {
            if member.status != MemberStatus::Active {
                continue;
            }

            let role = match task_type {
                "mining" if member.capabilities.has(&sena_core::capability::Capability::MineStone) => {
                    sena_core::identity::AgentRole::Worker
                }
                "combat" if member.capabilities.has(&sena_core::capability::Capability::MeleeCombat) => {
                    sena_core::identity::AgentRole::Defender
                }
                "gathering" if member.capabilities.has(&sena_core::capability::Capability::GatherPlants) => {
                    sena_core::identity::AgentRole::Worker
                }
                "support" if member.capabilities.has(&sena_core::capability::Capability::ManageHealth) => {
                    sena_core::identity::AgentRole::Support
                }
                _ => continue,
            };

            suggestions.push((member.agent_id, role));
        }

        suggestions
    }
}

impl Default for CoordinationManager {
    fn default() -> Self {
        Self::new()
    }
}