//! Group strategy evaluation.

use sena_core::identity::{GroupId, StrategyId, AgentId};
use sena_core::state::GroupState;
use sena_core::error::CoreError;
use std::collections::HashMap;

/// Group strategy evaluator.
pub struct StrategyEvaluator {
    // Evaluates group strategies
}

impl StrategyEvaluator {
    pub fn new() -> Self {
        Self {}
    }

    /// Evaluate a strategy.
    pub fn evaluate_strategy(
        &self,
        group_state: &GroupState,
        strategy: &GroupStrategy,
        performance: &StrategyPerformance,
    ) -> Result<StrategyEvaluation, CoreError> {
        let effectiveness = self.calculate_effectiveness(performance);
        let adaptability = self.calculate_adaptability(strategy, group_state);
        let resource_efficiency = self.calculate_resource_efficiency(performance);
        let risk_score = self.calculate_risk(performance);

        let overall_score = (effectiveness + adaptability + resource_efficiency - risk_score) / 3.0;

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
            group_id: group_state.group_id,
            overall_score,
            effectiveness,
            adaptability,
            resource_efficiency,
            risk_score,
            rating,
            recommendations: self.generate_recommendations(effectiveness, adaptability, resource_efficiency, risk_score),
        })
    }

    fn calculate_effectiveness(&self, performance: &StrategyPerformance) -> f32 {
        if performance.total_executions == 0 {
            return 0.0;
        }
        performance.successful_executions as f32 / performance.total_executions as f32
    }

    fn calculate_adaptability(&self, strategy: &GroupStrategy, group_state: &GroupState) -> f32 {
        // Check if strategy conditions match current group state
        let matches = strategy.conditions.iter()
            .filter(|c| self.condition_matches(c, group_state))
            .count();
        
        if strategy.conditions.is_empty() {
            0.5
        } else {
            matches as f32 / strategy.conditions.len() as f32
        }
    }

    fn condition_matches(&self, condition: &str, group_state: &GroupState) -> bool {
        // Simplified condition matching
        if condition.contains("has_capability") {
            // Would check capabilities
            true
        } else if condition.contains("min_agents") {
            group_state.members.len() >= 3
        } else {
            true
        }
    }

    fn calculate_resource_efficiency(&self, performance: &StrategyPerformance) -> f32 {
        if performance.total_resource_cost == 0.0 {
            return 1.0;
        }
        let value_per_resource = performance.total_value_gained / performance.total_resource_cost;
        (value_per_resource / 100.0).min(1.0)
    }

    fn calculate_risk(&self, performance: &StrategyPerformance) -> f32 {
        if performance.total_executions == 0 {
            return 0.5;
        }
        performance.failed_executions as f32 / performance.total_executions as f32
    }

    fn generate_recommendations(&self, effectiveness: f32, adaptability: f32, resource_efficiency: f32, risk: f32) -> Vec<String> {
        let mut recs = Vec::new();

        if effectiveness < 0.5 {
            recs.push("Low success rate - review strategy conditions and prerequisites".to_string());
        }
        if adaptability < 0.5 {
            recs.push("Strategy not well-adapted to current group state".to_string());
        }
        if resource_efficiency < 0.5 {
            recs.push("High resource cost - optimize resource usage".to_string());
        }
        if risk > 0.5 {
            recs.push("High failure rate - add safety checks or fallback behaviors".to_string());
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
    pub strategy_id: StrategyId,
    pub group_id: sena_core::identity::GroupId,
    pub overall_score: f32,
    pub effectiveness: f32,
    pub adaptability: f32,
    pub resource_efficiency: f32,
    pub risk_score: f32,
    pub rating: StrategyRating,
    pub recommendations: Vec<String>,
}

/// Strategy rating.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StrategyRating {
    Excellent,
    Good,
    Average,
    Poor,
    Critical,
}

impl Default for StrategyEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

use serde::{Deserialize, Serialize};