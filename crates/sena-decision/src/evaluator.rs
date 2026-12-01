//! Candidate evaluator for decision making.

use sena_core::identity::{AgentId, TaskId, Priority};
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use crate::candidate::{ActionCandidate, ActionSource};
use crate::pipeline::DecisionContext;

/// Candidate evaluator using utility AI.
pub struct CandidateEvaluator {
    min_utility_threshold: f32,
    weights: EvaluationWeights,
}

/// Evaluation weights for utility calculation.
#[derive(Debug, Clone)]
pub struct EvaluationWeights {
    pub task_priority: f32,
    pub survival_value: f32,
    pub resource_value: f32,
    pub group_benefit: f32,
    pub execution_cost: f32,
    pub risk_penalty: f32,
}

impl Default for EvaluationWeights {
    fn default() -> Self {
        Self {
            task_priority: 1.0,
            survival_value: 1.5,
            resource_value: 1.0,
            group_benefit: 1.2,
            execution_cost: -1.0,
            risk_penalty: -2.0,
        }
    }
}

/// Evaluation result with ranked candidates.
#[derive(Debug, Clone)]
pub struct EvaluationResult {
    pub ranked_candidates: Vec<RankedCandidate>,
    pub utility_scores: Vec<UtilityScore>,
    pub best_candidate: Option<RankedCandidate>,
}

/// Ranked candidate with utility score.
#[derive(Debug, Clone)]
pub struct RankedCandidate {
    pub candidate: ActionCandidate,
    pub utility_score: UtilityScore,
    pub rank: usize,
}

/// Utility score breakdown.
#[derive(Debug, Clone)]
pub struct UtilityScore {
    pub action_id: String,
    pub task_priority: f32,
    pub survival_value: f32,
    pub resource_value: f32,
    pub group_benefit: f32,
    pub execution_cost: f32,
    pub risk_penalty: f32,
    pub total: f32,
}

impl CandidateEvaluator {
    pub fn new(min_utility_threshold: f32) -> Self {
        Self {
            min_utility_threshold,
            weights: EvaluationWeights::default(),
        }
    }

    pub fn with_weights(mut self, weights: EvaluationWeights) -> Self {
        self.weights = weights;
        self
    }

    /// Evaluate candidates and rank by utility.
    pub async fn evaluate(
        &self,
        candidates: Vec<ActionCandidate>,
        context: &DecisionContext,
    ) -> Result<EvaluationResult, CoreError> {
        let mut scored = Vec::new();

        for candidate in candidates {
            let score = self.calculate_utility(&candidate, context).await?;

            if score.total >= self.min_utility_threshold {
                scored.push(RankedCandidate {
                    candidate,
                    utility_score: score,
                    rank: 0,
                });
            }
        }

        // Sort by total utility (descending)
        scored.sort_by(|a, b| b.utility_score.total.partial_cmp(&a.utility_score.total).unwrap());

        // Assign ranks
        for (i, candidate) in scored.iter_mut().enumerate() {
            candidate.rank = i + 1;
        }

        let best = scored.first().cloned();
        let utility_scores: Vec<_> = scored.iter().map(|c| c.utility_score.clone()).collect();

        Ok(EvaluationResult {
            ranked_candidates: scored,
            utility_scores,
            best_candidate: best,
        })
    }

    /// Calculate utility score for a candidate.
    async fn calculate_utility(
        &self,
        candidate: &ActionCandidate,
        context: &DecisionContext,
    ) -> Result<UtilityScore, CoreError> {
        let state = &context.agent_state;

        // Task priority score
        let task_priority = if context.task_id.is_some() {
            match candidate.source {
                ActionSource::UtilityAI | ActionSource::BehaviorTree => 1.0,
                ActionSource::Reflex => 0.5,
                ActionSource::LLMPlanner => 0.8,
                _ => 0.3,
            }
        } else {
            0.0
        } * self.weights.task_priority;

        // Survival value
        let survival_value = self.calculate_survival_value(candidate, state) * self.weights.survival_value;

        // Resource value
        let resource_value = self.calculate_resource_value(candidate, state) * self.weights.resource_value;

        // Group benefit
        let group_benefit = self.calculate_group_benefit(candidate, context) * self.weights.group_benefit;

        // Execution cost
        let execution_cost = candidate.estimated_cost * self.weights.execution_cost;

        // Risk penalty
        let risk_penalty = candidate.estimated_risk * self.weights.risk_penalty;

        let total = task_priority + survival_value + resource_value + group_benefit + execution_cost + risk_penalty;

        Ok(UtilityScore {
            action_id: candidate.action_id.clone(),
            task_priority,
            survival_value,
            resource_value,
            group_benefit,
            execution_cost,
            risk_penalty,
            total,
        })
    }

    fn calculate_survival_value(&self, candidate: &ActionCandidate, state: &AgentLocalState) -> f32 {
        let mut value = 0.0;

        // Healing actions have high survival value when health low
        if candidate.action_type == "heal" || candidate.action_type == "emergency_heal" {
            let health_ratio = state.health / state.max_health;
            value = (1.0 - health_ratio) * 2.0;
        }

        // Eating has survival value when hungry
        if candidate.action_type == "eat_food" || candidate.action_type == "emergency_eat" {
            let hunger_ratio = state.hunger / state.max_hunger;
            value = (1.0 - hunger_ratio) * 1.5;
        }

        // Retreat has survival value when threatened
        if candidate.action_type == "retreat" || candidate.action_type == "emergency_retreat" {
            match state.threat_level {
                sena_core::state::ThreatLevel::Critical => value = 2.0,
                sena_core::state::ThreatLevel::High => value = 1.5,
                sena_core::state::ThreatLevel::Moderate => value = 1.0,
                _ => value = 0.5,
            }
        }

        // Shelter has survival value when exposed
        if candidate.action_type == "find_shelter" {
            if state.active_threats.iter().any(|t| t.threat_level >= sena_core::state::ThreatLevel::Moderate) {
                value = 1.5;
            }
        }

        value
    }

    fn calculate_resource_value(&self, candidate: &ActionCandidate, state: &AgentLocalState) -> f32 {
        let mut value = 0.0;

        // Mining/gathering has resource value
        match candidate.action_type.as_str() {
            "mine_block" | "mine_vein" => value = 1.0,
            "chop_tree" => value = 0.8,
            "dig" => value = 0.5,
            "gather_plants" => value = 0.6,
            "farm_crops" => value = 0.7,
            "craft_item" => value = 0.8,
            "smelt_item" => value = 0.7,
            "deposit_items" => {
                // Higher value when inventory full
                if state.inventory.is_full() {
                    value = 1.5;
                } else {
                    value = 0.3;
                }
            }
            _ => value = 0.0,
        }

        // Adjust for inventory space
        if state.inventory.is_full() && candidate.action_type != "deposit_items" {
            value *= 0.5; // Reduce resource value if no space
        }

        value
    }

    fn calculate_group_benefit(&self, candidate: &ActionCandidate, context: &DecisionContext) -> f32 {
        let mut value = 0.0;

        // Help actions have group benefit
        if candidate.action_type == "request_help" || candidate.action_type == "offer_help" {
            value = 1.0;
        }

        // Handoff has group benefit
        if candidate.action_type == "request_handoff" {
            value = 0.8;
        }

        // Task actions benefit group if in group
        if !context.agent_state.group_memberships.is_empty() {
            match candidate.action_type.as_str() {
                "continue_task" => value = 0.5,
                "deposit_items" => value = 0.3,
                "follow_path" => value = 0.2,
                _ => value = 0.0,
            }
        }

        value
    }

    /// Update weights based on context.
    pub fn update_weights(&mut self, context: &DecisionContext) {
        let state = &context.agent_state;

        // Increase survival weight when health/hunger low
        if state.is_critical_health() || state.is_low_hunger() {
            self.weights.survival_value = 2.0;
            self.weights.task_priority = 0.5;
        }

        // Increase group weight when in group
        if !state.group_memberships.is_empty() {
            self.weights.group_benefit = 1.5;
        }

        // Increase risk penalty when threatened
        if state.threat_level >= sena_core::state::ThreatLevel::High {
            self.weights.risk_penalty = -3.0;
        }
    }
}