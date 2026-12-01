//! Decision engine - core decision making logic.

use std::sync::Arc;
use sena_core::identity::{AgentId, TaskId, DecisionId, CorrelationId};
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::event::WorldPosition;
use sena_core::error::CoreError;
use sena_observability::decision_trace::{DecisionTraceBuilder, DecisionTrace, DecisionOutcome};
use sena_safety::SafetyGate;
use sena_policy::PolicyEngine;
use crate::pipeline::{DecisionPipeline, DecisionContext};
use crate::candidate::{CandidateGenerator, ActionCandidate};
use crate::evaluator::{CandidateEvaluator, EvaluationResult};

/// Decision engine for agent decision making.
pub struct DecisionEngine {
    pipeline: DecisionPipeline,
    candidate_generator: CandidateGenerator,
    evaluator: CandidateEvaluator,
    safety_gate: Arc<SafetyGate>,
    policy_engine: Arc<PolicyEngine>,
    config: DecisionEngineConfig,
}

/// Decision engine configuration.
#[derive(Debug, Clone)]
pub struct DecisionEngineConfig {
    pub max_candidates: usize,
    pub min_utility_threshold: f32,
    pub enable_ai_planning: bool,
    pub ai_planning_interval: u64,
    pub trace_decisions: bool,
}

impl Default for DecisionEngineConfig {
    fn default() -> Self {
        Self {
            max_candidates: 10,
            min_utility_threshold: 0.1,
            enable_ai_planning: false,
            ai_planning_interval: 10,
            trace_decisions: true,
        }
    }
}

impl DecisionEngine {
    pub fn new(
        safety_gate: Arc<SafetyGate>,
        policy_engine: Arc<PolicyEngine>,
        config: DecisionEngineConfig,
    ) -> Self {
        Self {
            pipeline: DecisionPipeline::new(config.clone()),
            candidate_generator: CandidateGenerator::new(config.max_candidates),
            evaluator: CandidateEvaluator::new(config.min_utility_threshold),
            safety_gate,
            policy_engine,
            config,
        }
    }

    /// Make a decision for the current situation.
    pub async fn decide(
        &self,
        agent_id: AgentId,
        task_id: Option<TaskId>,
        agent_state: &AgentLocalState,
        world_state: &WorldState,
        available_actions: &[ActionCandidate],
    ) -> Result<DecisionResult, CoreError> {
        let decision_id = DecisionId::new();
        let correlation_id = CorrelationId::new();

        // Create decision context
        let context = DecisionContext {
            decision_id,
            correlation_id,
            agent_id,
            task_id,
            agent_state: agent_state.clone(),
            world_state: world_state.clone(),
            available_actions: available_actions.to_vec(),
            timestamp: chrono::Utc::now(),
        };

        // Run decision pipeline
        let pipeline_result = self.pipeline.run(context).await?;

        // Generate candidates if not provided
        let candidates = if pipeline_result.candidates.is_empty() {
            self.candidate_generator.generate(&pipeline_result).await?
        } else {
            pipeline_result.candidates
        };

        // Evaluate candidates
        let evaluation = self.evaluator.evaluate(candidates, &pipeline_result).await?;

        // Select best candidate
        let selected = self.select_best(&evaluation).await?;

        // Safety check
        let safety_result = self.safety_gate.check(
            agent_id,
            task_id,
            decision_id,
            &selected.action_type,
            selected.target.as_deref(),
            selected.parameters.clone(),
            agent_state,
        ).await;

        if !safety_result.passed {
            return Ok(DecisionResult {
                decision_id,
                selected_action: None,
                safety_result,
                evaluation,
                trace: None,
            });
        }

        // Create trace if enabled
        let trace = if self.config.trace_decisions {
            Some(self.create_trace(
                agent_id,
                decision_id,
                task_id,
                agent_state,
                world_state,
                &evaluation,
                &selected,
                &safety_result,
            ).await)
        } else {
            None
        };

        Ok(DecisionResult {
            decision_id,
            selected_action: Some(selected),
            safety_result,
            evaluation,
            trace,
        })
    }

    /// Select the best candidate from evaluation.
    async fn select_best(&self, evaluation: &EvaluationResult) -> Result<SelectedAction, CoreError> {
        evaluation.ranked_candidates.first()
            .cloned()
            .ok_or_else(|| CoreError::NoValidActions)
    }

    /// Create decision trace for auditability.
    async fn create_trace(
        &self,
        agent_id: AgentId,
        decision_id: DecisionId,
        task_id: Option<TaskId>,
        agent_state: &AgentLocalState,
        world_state: &WorldState,
        evaluation: &EvaluationResult,
        selected: &SelectedAction,
        safety_result: &sena_safety::gate::SafetyCheckResult,
    ) -> DecisionTrace {
        DecisionTraceBuilder::new(agent_id, decision_id)
            .task_id(task_id.unwrap_or_default())
            .agent_state(sena_observability::decision_trace::AgentDecisionState {
                health: agent_state.health,
                max_health: agent_state.max_health,
                hunger: agent_state.hunger,
                max_hunger: agent_state.max_hunger,
                position: agent_state.position,
                equipment_durability_avg: agent_state.equipment.armor_durability_avg(),
                inventory_fullness: if agent_state.inventory.max_slots > 0 {
                    agent_state.inventory.items.len() as f32 / agent_state.inventory.max_slots as f32
                } else { 0.0 },
                active_threats: agent_state.active_threats.len() as u32,
                current_task: agent_state.current_task.map(|t| t.to_string()),
                status: agent_state.status,
            })
            .world_state(sena_observability::decision_trace::WorldDecisionState {
                nearby_hostile_mobs: agent_state.nearby_entities.iter().filter(|e| e.is_hostile).count() as u32,
                nearby_neutral_mobs: agent_state.nearby_entities.iter().filter(|e| !e.is_hostile && !e.is_player).count() as u32,
                nearby_players: agent_state.nearby_players.len() as u32,
                light_level: 15, // Would come from world state
                weather: "clear".to_string(),
                time_of_day: 0,
                biome: "unknown".to_string(),
            })
            .candidates(evaluation.ranked_candidates.iter().map(|c| sena_observability::decision_trace::ActionCandidate {
                action_id: c.action_id.clone(),
                action_type: c.action_type.clone(),
                description: c.description.clone(),
                preconditions: c.preconditions.clone(),
                expected_outcome: c.expected_outcome.clone(),
                estimated_cost: c.estimated_cost,
                estimated_risk: c.estimated_risk,
                required_capabilities: c.required_capabilities.clone(),
                timeout_ms: c.timeout_ms,
                source: sena_observability::decision_trace::ActionSource::UtilityAI,
            }).collect())
            .selected_action(sena_observability::decision_trace::SelectedAction {
                action_id: selected.action_id.clone(),
                action_type: selected.action_type.clone(),
                reason: selected.reason.clone(),
                confidence: selected.confidence,
                risk_level: sena_observability::decision_trace::RiskLevel::from_u8(selected.risk_level as u8).unwrap_or(sena_observability::decision_trace::RiskLevel::Moderate),
                utility_score: selected.utility_score,
            })
            .utility_scores(evaluation.utility_scores.iter().map(|s| sena_observability::decision_trace::UtilityScore {
                action_id: s.action_id.clone(),
                task_priority: s.task_priority,
                survival_value: s.survival_value,
                resource_value: s.resource_value,
                group_benefit: s.group_benefit,
                execution_cost: s.execution_cost,
                risk_penalty: s.risk_penalty,
                total: s.total,
            }).collect())
            .risk_assessment(sena_observability::decision_trace::RiskAssessment {
                overall_risk: sena_observability::decision_trace::RiskLevel::from_u8(safety_result.risk_level as u8).unwrap_or(sena_observability::decision_trace::RiskLevel::Moderate),
                health_risk: 0.0,
                threat_risk: 0.0,
                environmental_risk: 0.0,
                resource_risk: 0.0,
                task_risk: 0.0,
                factors: Vec::new(),
            })
            .safety_check(sena_observability::decision_trace::SafetyCheckResult {
                passed: safety_result.passed,
                checks: safety_result.checks.iter().map(|c| sena_observability::decision_trace::SafetyCheck {
                    name: c.name.clone(),
                    passed: c.passed,
                    details: c.details.clone(),
                }).collect(),
                rejection_reason: safety_result.rejection_reason.clone(),
            })
            .build()
    }
}

/// Decision result.
#[derive(Debug, Clone)]
pub struct DecisionResult {
    pub decision_id: DecisionId,
    pub selected_action: Option<SelectedAction>,
    pub safety_result: sena_safety::gate::SafetyCheckResult,
    pub evaluation: EvaluationResult,
    pub trace: Option<DecisionTrace>,
}

/// Selected action with reasoning.
#[derive(Debug, Clone)]
pub struct SelectedAction {
    pub action_id: String,
    pub action_type: String,
    pub target: Option<String>,
    pub parameters: serde_json::Value,
    pub reason: Vec<String>,
    pub confidence: f32,
    pub risk_level: u8,
    pub utility_score: f32,
}

/// World state for decision making.
#[derive(Debug, Clone, Default)]
pub struct WorldState {
    pub nearby_entities: Vec<EntityInfo>,
    pub nearby_blocks: Vec<BlockInfo>,
    pub time_of_day: u64,
    pub weather: String,
    pub light_level: u8,
}

/// Entity info for decision making.
#[derive(Debug, Clone)]
pub struct EntityInfo {
    pub entity_id: u32,
    pub entity_type: String,
    pub position: WorldPosition,
    pub is_hostile: bool,
    pub distance: f64,
}

/// Block info for decision making.
#[derive(Debug, Clone)]
pub struct BlockInfo {
    pub position: WorldPosition,
    pub block_type: String,
    pub is_solid: bool,
    pub distance: f64,
}