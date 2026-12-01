//! Group evaluation engine.

use sena_core::identity::{GroupId, AgentId};
use sena_core::state::{GroupState, GroupPerformanceMetrics};
use sena_core::error::CoreError;

/// Group evaluator.
pub struct GroupEvaluator {
    // Evaluates group performance and effectiveness
}

impl GroupEvaluator {
    pub fn new() -> Self {
        Self {}
    }

    /// Evaluate group performance.
    pub fn evaluate(&self, group_state: &GroupState) -> Result<GroupEvaluation, CoreError> {
        let active_members = group_state.members.iter()
            .filter(|m| m.status == sena_core::state::MemberStatus::Active)
            .count();

        let total_members = group_state.members.len();
        let total_tasks = group_state.performance_metrics.tasks_completed + group_state.performance_metrics.tasks_failed;

        let success_rate = if total_tasks > 0 {
            group_state.performance_metrics.tasks_completed as f32 / total_tasks as f32
        } else {
            0.0
        };

        // Determine overall rating
        let rating = self.calculate_rating(
            success_rate,
            group_state.performance_metrics.agent_survival_rate,
            group_state.performance_metrics.resource_efficiency,
            group_state.performance_metrics.assistance_success_rate,
        );

        // Identify strengths and weaknesses
        let (strengths, weaknesses) = self.identify_strengths_weaknesses(&group_state.performance_metrics);

        // Generate recommendations
        let recommendations = self.generate_recommendations(&group_state.performance_metrics, &weaknesses);

        Ok(GroupEvaluation {
            group_id: group_state.group_id,
            rating,
            success_rate,
            active_members,
            total_members,
            total_tasks,
            tasks_completed: group_state.performance_metrics.tasks_completed,
            tasks_failed: group_state.performance_metrics.tasks_failed,
            avg_task_duration_ms: group_state.performance_metrics.avg_task_duration_ms,
            strengths,
            weaknesses,
            recommendations,
            evaluated_at: chrono::Utc::now(),
        })
    }

    fn calculate_rating(
        &self,
        success_rate: f32,
        survival_rate: f32,
        resource_efficiency: f32,
        assistance_rate: f32,
    ) -> GroupRating {
        let weighted = 
            success_rate * 0.4 +
            survival_rate * 0.3 +
            resource_efficiency * 0.2 +
            assistance_rate * 0.1;

        if weighted >= 0.85 {
            GroupRating::Excellent
        } else if weighted >= 0.7 {
            GroupRating::Good
        } else if weighted >= 0.5 {
            GroupRating::Average
        } else if weighted >= 0.3 {
            GroupRating::Poor
        } else {
            GroupRating::Critical
        }
    }

    fn identify_strengths_weaknesses(&self, metrics: &GroupPerformanceMetrics) -> (Vec<String>, Vec<String>) {
        let mut strengths = Vec::new();
        let mut weaknesses = Vec::new();

        if metrics.tasks_completed > 10 && metrics.tasks_failed as f32 / (metrics.tasks_completed + metrics.tasks_failed).max(1) as f32 < 0.1 {
            strengths.push("High task completion rate".to_string());
        } else if metrics.tasks_failed > metrics.tasks_completed {
            weaknesses.push("High task failure rate".to_string());
        }

        if metrics.agent_survival_rate > 0.9 {
            strengths.push("Excellent member survival".to_string());
        } else if metrics.agent_survival_rate < 0.5 {
            weaknesses.push("Low member survival rate".to_string());
        }

        if metrics.resource_efficiency > 0.8 {
            strengths.push("Efficient resource usage".to_string());
        } else if metrics.resource_efficiency < 0.4 {
            weaknesses.push("Poor resource efficiency".to_string());
        }

        if metrics.assistance_success_rate > 0.7 {
            strengths.push("Effective mutual assistance".to_string());
        } else if metrics.assistance_success_rate < 0.3 {
            weaknesses.push("Ineffective assistance system".to_string());
        }

        if metrics.handoff_success_rate > 0.7 {
            strengths.push("Smooth task handoffs".to_string());
        } else if metrics.handoff_success_rate < 0.3 {
            weaknesses.push("Problematic task handoffs".to_string());
        }

        (strengths, weaknesses)
    }

    fn generate_recommendations(&self, metrics: &GroupPerformanceMetrics, weaknesses: &[String]) -> Vec<String> {
        let mut recommendations = Vec::new();

        for weakness in weaknesses {
            match weakness.as_str() {
                "High task failure rate" => recommendations.push("Review task assignment strategy and agent capabilities".to_string()),
                "Low member survival rate" => recommendations.push("Improve threat assessment and retreat strategies".to_string()),
                "Poor resource efficiency" => recommendations.push("Optimize resource allocation and inventory management".to_string()),
                "Ineffective assistance system" => recommendations.push("Improve help request matching and dispatcher".to_string()),
                "Problematic task handoffs" => recommendations.push("Review handoff protocols and context transfer".to_string()),
                _ => {}
            }
        }

        if metrics.avg_task_duration_ms > 600_000.0 {
            recommendations.push("Consider task decomposition for long-running tasks".to_string());
        }

        if metrics.communication_latency_ms > 1000.0 {
            recommendations.push("Optimize group communication system".to_string());
        }

        recommendations
    }
}

/// Group evaluation result.
#[derive(Debug, Clone)]
pub struct GroupEvaluation {
    pub group_id: sena_core::identity::GroupId,
    pub rating: GroupRating,
    pub success_rate: f32,
    pub active_members: usize,
    pub total_members: usize,
    pub total_tasks: u64,
    pub tasks_completed: u64,
    pub tasks_failed: u64,
    pub avg_task_duration_ms: f64,
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
    pub recommendations: Vec<String>,
    pub evaluated_at: chrono::DateTime<chrono::Utc>,
}

/// Group performance rating.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupRating {
    Excellent,
    Good,
    Average,
    Poor,
    Critical,
}

impl Default for GroupEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

use serde::{Deserialize, Serialize};