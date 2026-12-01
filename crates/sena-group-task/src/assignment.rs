//! Task assignment for groups.

use sena_core::identity::{GroupId, AgentId, TaskId, Capability, Priority};
use sena_core::state::{GroupState, GroupMember, MemberStatus};
use sena_core::capability::CapabilityProfile;
use sena_core::error::CoreError;

/// Task assignment manager.
pub struct TaskAssignmentManager {
    // Manages task assignment strategies
}

impl TaskAssignmentManager {
    pub fn new() -> Self {
        Self {}
    }

    /// Assign task to best agent in group.
    pub fn assign_best_agent(
        &self,
        group_state: &GroupState,
        task_id: &TaskId,
        required_capabilities: &[Capability],
    ) -> Result<AgentId, CoreError> {
        let candidates: Vec<&GroupMember> = group_state.members.iter()
            .filter(|m| m.status == sena_core::state::MemberStatus::Active)
            .filter(|m| required_capabilities.iter().all(|c| m.capabilities.has(c)))
            .collect();

        if candidates.is_empty() {
            return Err(CoreError::InvalidInput {
                field: "candidates".to_string(),
                reason: "No suitable agent found".to_string(),
            });
        }

        // Score candidates
        let mut scored: Vec<_> = candidates.iter().map(|m| {
            let score = self.score_agent(m, required_capabilities);
            (m.agent_id, score)
        }).collect();

        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        Ok(scored[0].0)
    }

    fn score_agent(&self, member: &GroupMember, required: &[Capability]) -> f32 {
        let mut score = 0.0;

        // Capability match
        let cap_score = required.iter()
            .filter(|c| member.capabilities.has(c))
            .count() as f32 / required.len().max(1) as f32;
        score += cap_score * 0.4;

        // Health
        score += member.health_ratio * 0.2;

        // Current task load (negative weight)
        if member.current_task.is_some() {
            score -= 0.2;
        }

        // Contribution score
        score += member.contribution_score * 0.2;

        score.clamp(0.0, 1.0)
    }

    /// Distribute tasks evenly among agents.
    pub fn distribute_tasks(
        &self,
        group_state: &GroupState,
        tasks: &[sena_core::state::GroupTaskState],
    ) -> Vec<(TaskId, AgentId)> {
        let mut assignments = Vec::new();
        let mut agent_loads: std::collections::HashMap<AgentId, usize> = std::collections::HashMap::new();

        for task in tasks {
            if task.status != sena_core::identity::TaskStatus::Available {
                continue;
            }

            // Find agents with required capabilities
            let candidates: Vec<_> = group_state.members.iter()
                .filter(|m| m.status == sena_core::state::MemberStatus::Active)
                .filter(|m| task.required_capabilities.iter().all(|c| m.capabilities.has(c)))
                .collect();

            if candidates.is_empty() {
                continue;
            }

            // Find agent with lowest load
            let best = candidates.iter()
                .min_by_key(|m| agent_loads.get(&m.agent_id).copied().unwrap_or(0));

            if let Some(agent) = best {
                let load = agent_loads.entry(agent.agent_id).or_insert(0);
                *load += 1;
                assignments.push((task.task_id, agent.agent_id));
            }
        }

        assignments
    }
}

impl Default for TaskAssignmentManager {
    fn default() -> Self {
        Self::new()
    }
}