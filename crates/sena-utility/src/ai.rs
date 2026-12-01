//! Utility AI implementation.

use std::collections::HashMap;
use sena_core::identity::{AgentId, TaskId, Priority};
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use crate::scoring::{Scorer, UtilityScorer, ScoringContext};
use crate::curves::{ResponseCurve, LinearCurve, ExponentialCurve, LogisticCurve};

/// Utility AI for evaluating action utilities.
pub struct UtilityAI {
    scorers: HashMap<String, Box<dyn Scorer>>,
    curves: HashMap<String, Box<dyn ResponseCurve>>,
    config: UtilityConfig,
}

/// Utility AI configuration.
#[derive(Debug, Clone)]
pub struct UtilityConfig {
    pub default_curve: String,
    pub min_score_threshold: f32,
    pub dynamic_weights: bool,
}

impl Default for UtilityConfig {
    fn default() -> Self {
        Self {
            default_curve: "linear".to_string(),
            min_score_threshold: 0.01,
            dynamic_weights: true,
        }
    }
}

impl UtilityAI {
    pub fn new(config: UtilityConfig) -> Self {
        let mut ai = Self {
            scorers: HashMap::new(),
            curves: HashMap::new(),
            config,
        };

        // Register default scorers
        ai.register_scorer("survival", Box::new(SurvivalScorer));
        ai.register_scorer("task", Box::new(TaskScorer));
        ai.register_scorer("resource", Box::new(ResourceScorer));
        ai.register_scorer("group", Box::new(GroupScorer));
        ai.register_scorer("risk", Box::new(RiskScorer));

        // Register default curves
        ai.register_curve("linear", Box::new(LinearCurve::new()));
        ai.register_curve("exponential", Box::new(ExponentialCurve::new(2.0)));
        ai.register_curve("logistic", Box::new(LogisticCurve::new(1.0, 0.5)));

        ai
    }

    pub fn register_scorer(&mut self, name: impl Into<String>, scorer: Box<dyn Scorer>) {
        self.scorers.insert(name.into(), scorer);
    }

    pub fn register_curve(&mut self, name: impl Into<String>, curve: Box<dyn ResponseCurve>) {
        self.curves.insert(name.into(), curve);
    }

    /// Evaluate utility for all registered actions.
    pub async fn evaluate(&self, agent_state: &AgentLocalState) -> Result<UtilityResult, CoreError> {
        let context = ScoringContext {
            agent_state,
            task_id: agent_state.current_task,
            world_state: None, // Would be populated
        };

        let mut scores = HashMap::new();

        for (name, scorer) in &self.scorers {
            let score = scorer.score(&context).await?;
            if score >= self.config.min_score_threshold {
                scores.insert(name.clone(), score);
            }
        }

        // Apply response curves
        for (name, score) in scores.iter_mut() {
            let curve_name = self.config.default_curve.clone();
            if let Some(curve) = self.curves.get(&curve_name) {
                *score = curve.transform(*score);
            }
        }

        // Sort by score
        let mut sorted: Vec<_> = scores.into_iter().collect();
        sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        Ok(UtilityResult {
            scores: sorted,
            best_action: sorted.first().map(|(n, _)| n.clone()),
        })
    }

    /// Evaluate specific action.
    pub async fn evaluate_action(&self, action: &str, agent_state: &AgentLocalState) -> Result<f32, CoreError> {
        if let Some(scorer) = self.scorers.get(action) {
            let context = ScoringContext {
                agent_state,
                task_id: agent_state.current_task,
                world_state: None,
            };
            scorer.score(&context).await
        } else {
            Ok(0.0)
        }
    }
}

/// Utility evaluation result.
#[derive(Debug, Clone)]
pub struct UtilityResult {
    pub scores: Vec<(String, f32)>,
    pub best_action: Option<String>,
}

/// Survival scorer.
struct SurvivalScorer;

impl Scorer for SurvivalScorer {
    async fn score(&self, context: &ScoringContext) -> Result<f32, CoreError> {
        let state = context.agent_state;
        let health_ratio = state.health / state.max_health;
        let hunger_ratio = state.hunger / state.max_hunger;

        let survival_need = (1.0 - health_ratio.min(hunger_ratio)).max(0.0);
        Ok(survival_need)
    }
}

/// Task scorer.
struct TaskScorer;

impl Scorer for TaskScorer {
    async fn score(&self, context: &ScoringContext) -> Result<f32, CoreError> {
        if context.task_id.is_some() {
            Ok(0.8)
        } else {
            Ok(0.1)
        }
    }
}

/// Resource scorer.
struct ResourceScorer;

impl Scorer for ResourceScorer {
    async fn score(&self, context: &ScoringContext) -> Result<f32, CoreError> {
        let state = context.agent_state;
        if state.inventory.is_full() {
            Ok(1.0)
        } else {
            Ok(0.3)
        }
    }
}

/// Group scorer.
struct GroupScorer;

impl Scorer for GroupScorer {
    async fn score(&self, context: &ScoringContext) -> Result<f32, CoreError> {
        let state = context.agent_state;
        if !state.group_memberships.is_empty() {
            Ok(0.7)
        } else {
            Ok(0.0)
        }
    }
}

/// Risk scorer.
struct RiskScorer;

impl Scorer for RiskScorer {
    async fn score(&self, context: &ScoringContext) -> Result<f32, CoreError> {
        let state = context.agent_state;
        let threat_score = match state.threat_level {
            sena_core::state::ThreatLevel::Critical => 1.0,
            sena_core::state::ThreatLevel::High => 0.8,
            sena_core::state::ThreatLevel::Moderate => 0.5,
            sena_core::state::ThreatLevel::Low => 0.2,
            sena_core::state::ThreatLevel::None => 0.0,
        };
        Ok(threat_score)
    }
}