//! Group evaluation reports.

use sena_core::identity::GroupId;
use sena_core::state::GroupState;
use std::collections::HashMap;

/// Group report generator.
pub struct GroupReporter {
    // Generates group evaluation reports
}

impl GroupReporter {
    pub fn new() -> Self {
        Self {}
    }

    /// Generate group status report.
    pub fn generate_status_report(&self, group_state: &GroupState) -> GroupStatusReport {
        let active_members = group_state.members.iter()
            .filter(|m| m.status == sena_core::state::MemberStatus::Active)
            .count();

        GroupStatusReport {
            group_id: group_state.group_id,
            group_type: group_state.group_type,
            name: group_state.name.clone(),
            status: group_state.status,
            leader: group_state.leader,
            total_members: group_state.members.len(),
            active_members,
            objective: group_state.objective,
            performance: group_state.performance_metrics.clone(),
            generated_at: chrono::Utc::now(),
        }
    }

    /// Generate performance report.
    pub fn generate_performance_report(
        &self,
        group_state: &GroupState,
        period: chrono::Duration,
    ) -> GroupPerformanceReport {
        let evaluator = crate::evaluation::GroupEvaluator::new();
        let evaluation = evaluator.evaluate(group_state).unwrap_or_else(|_| crate::evaluation::GroupEvaluation {
            group_id: group_state.group_id,
            rating: crate::evaluation::GroupRating::Average,
            success_rate: 0.0,
            active_members: 0,
            total_members: 0,
            total_tasks: 0,
            tasks_completed: 0,
            tasks_failed: 0,
            avg_task_duration_ms: 0.0,
            strengths: Vec::new(),
            weaknesses: Vec::new(),
            recommendations: Vec::new(),
            evaluated_at: chrono::Utc::now(),
        });

        GroupPerformanceReport {
            group_id: group_state.group_id,
            period_start: chrono::Utc::now() - period,
            period_end: chrono::Utc::now(),
            evaluation,
            task_breakdown: TaskBreakdown::default(),
            resource_usage: ResourceUsage::default(),
            member_contributions: HashMap::new(),
            generated_at: chrono::Utc::now(),
        }
    }

    /// Generate strategy report.
    pub fn generate_strategy_report(
        &self,
        group_state: &GroupState,
    ) -> GroupStrategyReport {
        GroupStrategyReport {
            group_id: group_state.group_id,
            strategies: Vec::new(), // Would get from group memory
            top_strategies: Vec::new(),
            underperforming: Vec::new(),
            generated_at: chrono::Utc::now(),
        }
    }
}

/// Group status report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupStatusReport {
    pub group_id: sena_core::identity::GroupId,
    pub group_type: sena_core::identity::GroupType,
    pub name: String,
    pub status: sena_core::identity::GroupStatus,
    pub leader: Option<sena_core::identity::AgentId>,
    pub total_members: usize,
    pub active_members: usize,
    pub objective: Option<sena_core::identity::TaskId>,
    pub performance: sena_core::state::GroupPerformanceMetrics,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}

/// Group performance report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupPerformanceReport {
    pub group_id: sena_core::identity::GroupId,
    pub period_start: chrono::DateTime<chrono::Utc>,
    pub period_end: chrono::DateTime<chrono::Utc>,
    pub evaluation: crate::evaluation::GroupEvaluation,
    pub task_breakdown: TaskBreakdown,
    pub resource_usage: ResourceUsage,
    pub member_contributions: HashMap<sena_core::identity::AgentId, f32>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}

/// Task breakdown.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaskBreakdown {
    pub by_type: HashMap<String, TaskTypeStats>,
    pub by_status: HashMap<String, u64>,
    pub by_priority: HashMap<String, u64>,
}

/// Task type stats.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskTypeStats {
    pub count: u64,
    pub completed: u64,
    pub failed: u64,
    pub avg_duration_ms: f64,
}

/// Resource usage.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResourceUsage {
    pub total_items_collected: HashMap<String, u64>,
    pub total_items_consumed: HashMap<String, u64>,
    pub efficiency: f32,
}

/// Group strategy report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupStrategyReport {
    pub group_id: sena_core::identity::GroupId,
    pub strategies: Vec<StrategyReportEntry>,
    pub top_strategies: Vec<StrategyId>,
    pub underperforming: Vec<StrategyId>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}

/// Strategy report entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyReportEntry {
    pub strategy_id: sena_core::identity::StrategyId,
    pub name: String,
    pub executions: u64,
    pub success_rate: f32,
    pub avg_duration_ms: u64,
    pub resource_cost: f32,
    pub rating: crate::strategy::StrategyRating,
}

impl Default for GroupReporter {
    fn default() -> Self {
        Self::new()
    }
}

use serde::{Deserialize, Serialize};