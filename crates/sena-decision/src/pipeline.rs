//! Decision pipeline stages.

use std::collections::HashMap;
use sena_core::identity::{AgentId, TaskId, DecisionId, CorrelationId};
use sena_core::state::AgentLocalState;
use sena_core::event::WorldPosition;
use sena_core::error::CoreError;
use crate::candidate::ActionCandidate;

/// Decision pipeline for processing decision stages.
pub struct DecisionPipeline {
    config: DecisionPipelineConfig,
    stages: Vec<Box<dyn PipelineStage>>,
}

/// Pipeline configuration.
#[derive(Debug, Clone)]
pub struct DecisionPipelineConfig {
    pub max_candidates: usize,
    pub min_utility_threshold: f32,
    pub enable_ai_planning: bool,
    pub ai_planning_interval: u64,
}

impl Default for DecisionPipelineConfig {
    fn default() -> Self {
        Self {
            max_candidates: 10,
            min_utility_threshold: 0.1,
            enable_ai_planning: false,
            ai_planning_interval: 10,
        }
    }
}

/// Pipeline stage trait.
pub trait PipelineStage: Send + Sync {
    fn name(&self) -> &str;
    async fn process(&self, context: &mut DecisionContext) -> Result<(), CoreError>;
}

/// Decision context passed through pipeline.
#[derive(Debug, Clone)]
pub struct DecisionContext {
    pub decision_id: DecisionId,
    pub correlation_id: CorrelationId,
    pub agent_id: AgentId,
    pub task_id: Option<TaskId>,
    pub agent_state: AgentLocalState,
    pub world_state: WorldState,
    pub available_actions: Vec<ActionCandidate>,
    pub candidates: Vec<ActionCandidate>,
    pub selected_action: Option<SelectedAction>,
    pub utility_scores: Vec<UtilityScore>,
    pub risk_assessment: RiskAssessment,
    pub safety_check: SafetyCheckResult,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// World state for pipeline.
#[derive(Debug, Clone, Default)]
pub struct WorldState {
    pub nearby_entities: Vec<EntityInfo>,
    pub nearby_blocks: Vec<BlockInfo>,
    pub time_of_day: u64,
    pub weather: String,
    pub light_level: u8,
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

/// Selected action.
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

/// Utility score.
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

/// Risk assessment.
#[derive(Debug, Clone)]
pub struct RiskAssessment {
    pub overall_risk: u8,
    pub health_risk: f32,
    pub threat_risk: f32,
    pub environmental_risk: f32,
    pub resource_risk: f32,
    pub task_risk: f32,
    pub factors: Vec<RiskFactor>,
}

/// Risk factor.
#[derive(Debug, Clone)]
pub struct RiskFactor {
    pub name: String,
    pub level: u8,
    pub description: String,
    pub mitigation: Option<String>,
}

/// Safety check result.
#[derive(Debug, Clone)]
pub struct SafetyCheckResult {
    pub passed: bool,
    pub checks: Vec<SafetyCheck>,
    pub rejection_reason: Option<String>,
}

/// Safety check.
#[derive(Debug, Clone)]
pub struct SafetyCheck {
    pub name: String,
    pub passed: bool,
    pub details: String,
    pub severity: u8,
}

impl DecisionPipeline {
    pub fn new(config: DecisionPipelineConfig) -> Self {
        let mut pipeline = Self {
            config,
            stages: Vec::new(),
        };

        // Add default stages
        pipeline.add_stage(Box::new(ObserveStage));
        pipeline.add_stage(Box::new(UpdateStateStage));
        pipeline.add_stage(Box::new(EmergencyCheckStage));
        pipeline.add_stage(Box::new(TaskCheckStage));
        pipeline.add_stage(Box::new(KnowledgeRetrievalStage));
        pipeline.add_stage(Box::new(CandidateGenerationStage));
        pipeline.add_stage(Box::new(CandidateEvaluationStage));
        pipeline.add_stage(Box::new(ActionSelectionStage));
        pipeline.add_stage(Box::new(SafetyValidationStage));
        pipeline.add_stage(Box::new(ActionExecutionStage));

        pipeline
    }

    pub fn add_stage(&mut self, stage: Box<dyn PipelineStage>) {
        self.stages.push(stage);
    }

    pub async fn run(&self, mut context: DecisionContext) -> Result<DecisionContext, CoreError> {
        for stage in &self.stages {
            stage.process(&mut context).await?;
        }
        Ok(context)
    }
}

/// Stage 1: Observe - gather perception data.
struct ObserveStage;

impl PipelineStage for ObserveStage {
    fn name(&self) -> &str { "observe" }

    async fn process(&self, context: &mut DecisionContext) -> Result<(), CoreError> {
        // Perception data already in context.world_state
        Ok(())
    }
}

/// Stage 2: Update State - refresh local state.
struct UpdateStateStage;

impl PipelineStage for UpdateStateStage {
    fn name(&self) -> &str { "update_state" }

    async fn process(&self, context: &mut DecisionContext) -> Result<(), CoreError> {
        // State already updated from perception
        Ok(())
    }
}

/// Stage 3: Emergency Check - check for emergency conditions.
struct EmergencyCheckStage;

impl PipelineStage for EmergencyCheckStage {
    fn name(&self) -> &str { "emergency_check" }

    async fn process(&self, context: &mut DecisionContext) -> Result<(), CoreError> {
        let state = &context.agent_state;

        // Check critical health
        if state.health / state.max_health < 0.3 {
            context.metadata.insert("emergency".to_string(), serde_json::json!("critical_health"));
        }

        // Check critical hunger
        if state.hunger / state.max_hunger < 0.3 {
            context.metadata.insert("emergency".to_string(), serde_json::json!("critical_hunger"));
        }

        // Check critical threat
        if state.threat_level >= sena_core::state::ThreatLevel::Critical {
            context.metadata.insert("emergency".to_string(), serde_json::json!("critical_threat"));
        }

        Ok(())
    }
}

/// Stage 4: Task Check - verify current task.
struct TaskCheckStage;

impl PipelineStage for TaskCheckStage {
    fn name(&self) -> &str { "task_check" }

    async fn process(&self, context: &mut DecisionContext) -> Result<(), CoreError> {
        if let Some(task_id) = context.task_id {
            // Verify task still valid
            context.metadata.insert("task_id".to_string(), serde_json::json!(task_id.to_string()));
        }
        Ok(())
    }
}

/// Stage 5: Knowledge Retrieval - get relevant knowledge.
struct KnowledgeRetrievalStage;

impl PipelineStage for KnowledgeRetrievalStage {
    fn name(&self) -> &str { "knowledge_retrieval" }

    async fn process(&self, context: &mut DecisionContext) -> Result<(), CoreError> {
        // In real implementation, query memory system
        context.metadata.insert("knowledge_retrieved".to_string(), serde_json::json!(false));
        Ok(())
    }
}

/// Stage 6: Candidate Generation - generate action candidates.
struct CandidateGenerationStage;

impl PipelineStage for CandidateGenerationStage {
    fn name(&self) -> &str { "candidate_generation" }

    async fn process(&self, context: &mut DecisionContext) -> Result<(), CoreError> {
        // Candidates generated externally or from available_actions
        context.candidates = context.available_actions.clone();
        Ok(())
    }
}

/// Stage 7: Candidate Evaluation - evaluate candidates.
struct CandidateEvaluationStage;

impl PipelineStage for CandidateEvaluationStage {
    fn name(&self) -> &str { "candidate_evaluation" }

    async fn process(&self, context: &mut DecisionContext) -> Result<(), CoreError> {
        // Evaluation done externally
        Ok(())
    }
}

/// Stage 8: Action Selection - select best action.
struct ActionSelectionStage;

impl PipelineStage for ActionSelectionStage {
    fn name(&self) -> &str { "action_selection" }

    async fn process(&self, context: &mut DecisionContext) -> Result<(), CoreError> {
        // Selection done externally
        Ok(())
    }
}

/// Stage 9: Safety Validation - validate action safety.
struct SafetyValidationStage;

impl PipelineStage for SafetyValidationStage {
    fn name(&self) -> &str { "safety_validation" }

    async fn process(&self, context: &mut DecisionContext) -> Result<(), CoreError> {
        // Safety check done externally
        Ok(())
    }
}

/// Stage 10: Action Execution - execute selected action.
struct ActionExecutionStage;

impl PipelineStage for ActionExecutionStage {
    fn name(&self) -> &str { "action_execution" }

    async fn process(&self, context: &mut DecisionContext) -> Result<(), CoreError> {
        // Execution done externally
        Ok(())
    }
}