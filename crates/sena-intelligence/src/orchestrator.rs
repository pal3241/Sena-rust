//! Intelligence orchestrator - coordinates all intelligence systems.

use std::sync::Arc;
use sena_core::identity::{AgentId, TaskId};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_decision::{DecisionEngine, DecisionResult};
use sena_fsm::FSM;
use sena_behavior::BehaviorTree;
use sena_utility::UtilityAI;
use sena_llm::LLMPlanner;
use sena_vlm::VLMProcessor;
use sena_ai_orchestrator::AIOrchestrator;
use sena_threat::ThreatAssessor;
use sena_risk::RiskEvaluator;
use sena_safety::SafetyGate;
use sena_observability::ComponentLogger;

/// Intelligence orchestrator for coordinating all intelligence subsystems.
pub struct IntelligenceOrchestrator {
    decision_engine: Arc<DecisionEngine>,
    fsm: Arc<FSM>,
    behavior_tree: Arc<BehaviorTree>,
    utility_ai: Arc<UtilityAI>,
    llm_planner: Option<Arc<LLMPlanner>>,
    vlm_processor: Option<Arc<VLMProcessor>>,
    ai_orchestrator: Option<Arc<AIOrchestrator>>,
    threat_assessor: Arc<ThreatAssessor>,
    risk_evaluator: Arc<RiskEvaluator>,
    safety_gate: Arc<SafetyGate>,
    config: IntelligenceConfig,
    logger: ComponentLogger,
}

/// Intelligence configuration.
#[derive(Debug, Clone)]
pub struct IntelligenceConfig {
    pub enable_fsm: bool,
    pub enable_behavior_tree: bool,
    pub enable_utility_ai: bool,
    pub enable_llm: bool,
    pub enable_vlm: bool,
    pub decision_interval_ms: u64,
    pub threat_check_interval_ms: u64,
}

impl Default for IntelligenceConfig {
    fn default() -> Self {
        Self {
            enable_fsm: true,
            enable_behavior_tree: true,
            enable_utility_ai: true,
            enable_llm: false,
            enable_vlm: false,
            decision_interval_ms: 100,
            threat_check_interval_ms: 500,
        }
    }
}

impl IntelligenceOrchestrator {
    pub fn new(
        decision_engine: Arc<DecisionEngine>,
        fsm: Arc<FSM>,
        behavior_tree: Arc<BehaviorTree>,
        utility_ai: Arc<UtilityAI>,
        threat_assessor: Arc<ThreatAssessor>,
        risk_evaluator: Arc<RiskEvaluator>,
        safety_gate: Arc<SafetyGate>,
        config: IntelligenceConfig,
    ) -> Self {
        Self {
            decision_engine,
            fsm,
            behavior_tree,
            utility_ai,
            llm_planner: None,
            vlm_processor: None,
            ai_orchestrator: None,
            threat_assessor,
            risk_evaluator,
            safety_gate,
            config,
            logger: ComponentLogger::new("intelligence"),
        }
    }

    pub fn with_llm(mut self, llm: Arc<LLMPlanner>) -> Self {
        self.llm_planner = Some(llm);
        self
    }

    pub fn with_vlm(mut self, vlm: Arc<VLMProcessor>) -> Self {
        self.vlm_processor = Some(vlm);
        self
    }

    pub fn with_ai_orchestrator(mut self, ai: Arc<AIOrchestrator>) -> Self {
        self.ai_orchestrator = Some(ai);
        self
    }

    /// Run one intelligence cycle.
    pub async fn tick(
        &self,
        agent_id: AgentId,
        task_id: Option<TaskId>,
        agent_state: &AgentLocalState,
    ) -> Result<IntelligenceResult, CoreError> {
        // Update FSM
        if self.config.enable_fsm {
            self.fsm.update(agent_id, agent_state).await?;
        }

        // Assess threats
        let threat_assessment = self.threat_assessor.assess(agent_state).await?;

        // Evaluate risk
        let risk_assessment = self.risk_evaluator.evaluate(agent_state, &threat_assessment).await?;

        // Run behavior tree
        let behavior_result = if self.config.enable_behavior_tree {
            Some(self.behavior_tree.execute(agent_id, agent_state).await?)
        } else {
            None
        };

        // Run utility AI for candidate evaluation
        let utility_result = if self.config.enable_utility_ai {
            Some(self.utility_ai.evaluate(agent_state).await?)
        } else {
            None
        };

        // Make decision
        let decision = self.decision_engine.decide(
            agent_id,
            task_id,
            agent_state,
            &WorldState::from_agent_state(agent_state),
            &[],
        ).await?;

        Ok(IntelligenceResult {
            threat_assessment,
            risk_assessment,
            behavior_result,
            utility_result,
            decision,
        })
    }

    /// Request high-level plan from LLM.
    pub async fn request_plan(&self, agent_id: AgentId, goal: &str) -> Result<Plan, CoreError> {
        if let Some(llm) = &self.llm_planner {
            llm.create_plan(agent_id, goal).await
        } else {
            Err(CoreError::LlmProviderUnavailable { provider: "none".to_string() })
        }
    }

    /// Process visual input.
    pub async fn process_visual(&self, agent_id: AgentId, image_data: &[u8]) -> Result<VisualObservation, CoreError> {
        if let Some(vlm) = &self.vlm_processor {
            vlm.analyze(agent_id, image_data).await
        } else {
            Err(CoreError::NotImplemented { feature: "VLM".to_string() })
        }
    }
}

/// Intelligence cycle result.
#[derive(Debug, Clone)]
pub struct IntelligenceResult {
    pub threat_assessment: ThreatAssessment,
    pub risk_assessment: RiskAssessment,
    pub behavior_result: Option<BehaviorResult>,
    pub utility_result: Option<UtilityResult>,
    pub decision: DecisionResult,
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

impl WorldState {
    pub fn from_agent_state(state: &AgentLocalState) -> Self {
        Self {
            nearby_entities: state.nearby_entities.iter().map(|e| EntityInfo {
                entity_id: e.entity_id,
                entity_type: e.entity_type.clone(),
                position: e.position,
                is_hostile: e.is_hostile,
                distance: e.distance,
            }).collect(),
            nearby_blocks: state.nearby_blocks.iter().map(|b| BlockInfo {
                position: b.position,
                block_type: b.block_type.clone(),
                is_solid: b.is_solid,
                distance: state.position.distance_to(&b.position),
            }).collect(),
            time_of_day: 0,
            weather: "clear".to_string(),
            light_level: 15,
        }
    }
}

/// Entity info.
#[derive(Debug, Clone)]
pub struct EntityInfo {
    pub entity_id: u32,
    pub entity_type: String,
    pub position: sena_core::event::WorldPosition,
    pub is_hostile: bool,
    pub distance: f64,
}

/// Block info.
#[derive(Debug, Clone)]
pub struct BlockInfo {
    pub position: sena_core::event::WorldPosition,
    pub block_type: String,
    pub is_solid: bool,
    pub distance: f64,
}

/// Threat assessment result.
#[derive(Debug, Clone)]
pub struct ThreatAssessment {
    pub level: ThreatLevel,
    pub threats: Vec<ThreatInfo>,
    pub recommendation: ThreatRecommendation,
}

/// Threat level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreatLevel {
    Safe,
    Low,
    Moderate,
    High,
    Critical,
}

/// Threat info.
#[derive(Debug, Clone)]
pub struct ThreatInfo {
    pub entity_type: String,
    pub distance: f64,
    pub threat_level: ThreatLevel,
    pub attack_range: f64,
}

/// Threat recommendation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreatRecommendation {
    Continue,
    Monitor,
    Reposition,
    Retreat,
    Emergency,
}

/// Risk assessment result.
#[derive(Debug, Clone)]
pub struct RiskAssessment {
    pub overall_risk: RiskLevel,
    pub factors: Vec<RiskFactor>,
}

/// Risk level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskLevel {
    None,
    Low,
    Moderate,
    High,
    Critical,
}

/// Risk factor.
#[derive(Debug, Clone)]
pub struct RiskFactor {
    pub name: String,
    pub level: RiskLevel,
    pub description: String,
}

/// Behavior tree result.
#[derive(Debug, Clone)]
pub struct BehaviorResult {
    pub status: BehaviorStatus,
    pub active_node: Option<String>,
    pub actions: Vec<String>,
}

/// Behavior status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BehaviorStatus {
    Running,
    Success,
    Failure,
    Cancelled,
}

/// Utility AI result.
#[derive(Debug, Clone)]
pub struct UtilityResult {
    pub top_actions: Vec<ScoredAction>,
}

/// Scored action.
#[derive(Debug, Clone)]
pub struct ScoredAction {
    pub action: String,
    pub score: f32,
}

/// High-level plan.
#[derive(Debug, Clone)]
pub struct Plan {
    pub goal: String,
    pub steps: Vec<PlanStep>,
    pub conditions: PlanConditions,
}

/// Plan step.
#[derive(Debug, Clone)]
pub struct PlanStep {
    pub action: String,
    pub parameters: serde_json::Value,
    pub preconditions: Vec<String>,
    pub expected_outcome: String,
}

/// Plan conditions.
#[derive(Debug, Clone, Default)]
pub struct PlanConditions {
    pub minimum_health: f32,
    pub minimum_hunger: f32,
    pub required_items: Vec<String>,
}

/// Visual observation from VLM.
#[derive(Debug, Clone)]
pub struct VisualObservation {
    pub observation: String,
    pub confidence: f32,
    pub evidence: String,
}