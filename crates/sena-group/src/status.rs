//! Group status monitoring.

use sena_core::identity::{GroupId, AgentId, GroupStatus};
use sena_core::state::{GroupState, GroupMember, MemberStatus, GroupPerformanceMetrics};
use sena_core::error::CoreError;

/// Group status monitor.
pub struct GroupStatusMonitor {
    // Monitors group status and performance
}

impl GroupStatusMonitor {
    pub fn new() -> Self {
        Self {}
    }

    /// Evaluate group status based on member conditions.
    pub fn evaluate_status(&self, group_state: &GroupState) -> GroupStatus {
        let active_count = group_state.members.iter()
            .filter(|m| m.status == sena_core::state::MemberStatus::Active)
            .count();

        let total_count = group_state.members.len();

        if total_count == 0 {
            return GroupStatus::Disbanded;
        }

        if active_count == 0 {
            return GroupStatus::Disbanded;
        }

        // Check if understaffed
        let min_required = 2;
        if active_count < min_required {
            return GroupStatus::Understaffed;
        }

        // Check if overloaded
        let max_capacity = 8;
        if active_count > max_capacity {
            return GroupStatus::Overloaded;
        }

        // Check if any member in danger
        let in_danger = group_state.members.iter()
            .any(|m| m.status == sena_core::state::MemberStatus::InDanger);
        if in_danger {
            // Still active but with members in danger
        }

        GroupStatus::Active
    }

    /// Check if group needs attention.
    pub fn needs_attention(&self, group_state: &GroupState) -> bool {
        let status = self.evaluate_status(group_state);
        matches!(status, GroupStatus::Understaffed | GroupStatus::Overloaded | GroupStatus::Paused)
    }

    /// Get status summary.
    pub fn status_summary(&self, group_state: &GroupState) -> StatusSummary {
        let total = group_state.members.len();
        let active = group_state.members.iter().filter(|m| m.status == sena_core::state::MemberStatus::Active).count();
        let in_danger = group_state.members.iter().filter(|m| m.status == sena_core::state::MemberStatus::InDanger).count();
        let offline = group_state.members.iter().filter(|m| m.status == sena_core::state::MemberStatus::Offline).count();

        StatusSummary {
            total_members: total,
            active_members: active,
            in_danger: in_danger,
            offline_members: offline,
            current_status: self.evaluate_status(group_state),
        }
    }

    /// Update performance metrics.
    pub fn update_performance(
        &self,
        group_state: &mut sena_core::state::GroupState,
        task_completed: bool,
        task_duration_ms: u64,
    ) {
        let metrics = &mut group_state.performance_metrics;
        
        if task_completed {
            metrics.tasks_completed += 1;
        } else {
            metrics.tasks_failed += 1;
        }

        // Update average task duration
        let total_tasks = metrics.tasks_completed + metrics.tasks_failed;
        if total_tasks > 0 {
            metrics.avg_task_duration_ms = 
                (metrics.avg_task_duration_ms * (total_tasks - 1) as f64 + task_duration_ms as f64) 
                / total_tasks as f64;
        }
    }
}

/// Status summary.
#[derive(Debug, Clone)]
pub struct StatusSummary {
    pub total_members: usize,
    pub active_members: usize,
    pub in_danger: usize,
    pub offline_members: usize,
    pub current_status: GroupStatus,
}

impl Default for GroupStatusMonitor {
    fn default() -> Self {
        Self::new()
    }
}