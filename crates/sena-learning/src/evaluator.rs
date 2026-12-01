//! Strategy learning evaluator.

use sena_core::identity::{StrategyId, GroupId, AgentId};
use sena_core::state::StrategyEntry;
use sena_core::error::CoreError;

/// Strategy learning evaluator.
pub struct LearningEvaluator {
    // Evaluates strategies for learning
}

impl LearningEvaluator {
    pub fn new() -> Self {
        Self {}
    }

    /// Evaluate strategy performance.
    pub fn evaluate(
        &self,
        strategy: &StrategyEntry,
        performance: &StrategyPerformance,
    ) -> Result<StrategyEvaluation, sena_core::error::CoreError> {
        let success_rate = if performance.total_executions > 0 {
            performance.successful_executions as f32 / performance.total_executions as f32
        } else {
            0.0
        };

        let avg_duration = if performance.total_executions > 0 {
            performance.avg_duration_ms
        } else {
            0
        };

        let resource_efficiency = if performance.total_resource_cost > 0.0 {
            performance.total_value_gained / performance.total_resource_cost
        } else {
            0.0
        };

        let risk = if performance.total_executions > 0 {
            performance.failed_executions as f32 / performance.total_executions as f32
        } else {
            0.0
        };

        let overall_score = (success_rate * 0.4) + (resource_efficiency * 0.3) - (risk * 0.3);

        let rating = if overall_score >= 0.8 {
            StrategyRating::Excellent
        } else if overall_score >= 0.6 {
            StrategyRating::Good
        } else if overall_score >= 0.4 {
            StrategyRating::Average
        } else if overall_score >= 0.2 {
            StrategyRating::Poor
        } else {
            StrategyRating::Critical
        };

        Ok(StrategyEvaluation {
            strategy_id: strategy.strategy_id,
            overall_score,
            success_rate,
            avg_duration_ms: avg_duration,
            resource_efficiency,
            risk,
            rating,
            recommendations: self.generate_recommendations(success_rate, resource_efficiency, risk),
        })
    }

    fn generate_recommendations(&self, success_rate: f32, resource_efficiency: f32, risk: f32) -> Vec<String> {
        let mut recs = Vec::new();

        if success_rate < 0.5 {
            recs.push("Low success rate - add preconditions or improve strategy".to_string());
        }
        if resource_efficiency < 1.0 {
            recs.push("Resource cost exceeds value - optimize resource usage".to_string());
        }
        if risk > 0.3 {
            recs.push("High risk - add safety checks or fallback behaviors".to_string());
        }
        if risk > 0.5 {
            recs.push("Very high risk - consider deprecating strategy".to_string());
        }

        recs
    }
}

/// Strategy performance data.
#[derive(Debug, Clone)]
pub struct StrategyPerformance {
    pub total_executions: u64,
    pub successful_executions: u64,
    pub failed_executions: u64,
    pub total_resource_cost: f32,
    pub total_value_gained: f32,
    pub avg_duration_ms: u64,
    pub last_executed: Option<chrono::DateTime<chrono::Utc>>,
}

/// Strategy evaluation result.
#[derive(Debug, Clone)]
pub struct StrategyEvaluation {
    pub strategy_id: sena_core::identity::StrategyId,
    pub overall_score: f32,
    pub success_rate: f32,
    pub avg_duration_ms: u64,
    pub resource_efficiency: f32,
    pub risk: f32,
    pub rating: StrategyRating,
    pub recommendations: Vec<String>,
}

/// Strategy rating.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrategyRating {
    Excellent,
    Good,
    Average,
    Poor,
    Critical,
}

impl Default for LearningEvaluator {
    fn default() -> Self {
        Self::new()
    }
}