//! Group evaluation metrics.

use sena_core::identity::{GroupId, AgentId, TaskId};
use sena_core::state::GroupPerformanceMetrics;
use std::collections::HashMap;

/// Group metrics calculator.
pub struct GroupMetrics {
    // Calculates group performance metrics
}

impl GroupMetrics {
    pub fn new() -> Self {
        Self {}
    }

    /// Calculate group metrics from state.
    pub fn calculate(&self, group_state: &sena_core::state::GroupState) -> GroupMetricsResult {
        let active_members = group_state.members.iter()
            .filter(|m| m.status == sena_core::state::MemberStatus::Active)
            .count();

        let total_tasks = group_state.performance_metrics.tasks_completed + group_state.performance_metrics.tasks_failed;
        
        GroupMetricsResult {
            group_id: group_state.group_id,
            active_members,
            total_members: group_state.members.len(),
            tasks_completed: group_state.performance_metrics.tasks_completed,
            tasks_failed: group_state.performance_metrics.tasks_failed,
            success_rate: if total_tasks > 0 {
                group_state.performance_metrics.tasks_completed as f32 / total_tasks as f32
            } else {
                0.0
            },
            avg_task_duration_ms: group_state.performance_metrics.avg_task_duration_ms,
            assistance_success_rate: group_state.performance_metrics.assistance_success_rate,
            handoff_success_rate: group_state.performance_metrics.handoff_success_rate,
            resource_efficiency: group_state.performance_metrics.resource_efficiency,
            member_survival_rate: group_state.performance_metrics.agent_survival_rate,
            communication_latency_ms: group_state.performance_metrics.communication_latency_ms,
            coordination_overhead_ms: group_state.performance_metrics.coordination_overhead_ms,
        }
    }

    /// Calculate member contribution scores.
    pub fn calculate_contributions(&self, group_state: &sena_core::state::GroupState) -> HashMap<sena_core::identity::AgentId, f32> {
        let mut contributions = HashMap::new();

        for member in &group_state.members {
            let mut score = 0.0;

            // Task completion contribution
            // Would need task history

            // Assistance contribution
            score += member.contribution_score * 0.3;

            // Survival bonus
            if member.status == sena_core::state::MemberStatus::Active {
                score += 0.2;
            }

            // Health factor
            score += member.health_ratio * 0.2;

            contributions.insert(member.agent_id, score.clamp(0.0, 1.0));
        }

        contributions
    }
}

/// Group metrics result.
#[derive(Debug, Clone)]
pub struct GroupMetricsResult {
    pub group_id: sena_core::identity::GroupId,
    pub active_members: usize,
    pub total_members: usize,
    pub tasks_completed: u64,
    pub tasks_failed: u64,
    pub success_rate: f32,
    pub avg_task_duration_ms: f64,
    pub assistance_success_rate: f32,
    pub handoff_success_rate: f32,
    pub resource_efficiency: f32,
    pub member_survival_rate: f32,
    pub communication_latency_ms: f64,
    pub coordination_overhead_ms: f64,
}

impl Default for GroupMetrics {
    fn default() -> Self {
        Self::new()
    }
}