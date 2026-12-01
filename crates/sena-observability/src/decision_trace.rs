//! Decision tracing for auditability.

use std::collections::VecDeque;
use std::sync::Arc;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::event::WorldPosition;
use uuid::Uuid;

/// Decision trace record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionTrace {
    pub trace_id: Uuid,
    pub decision_id: DecisionId,
    pub agent_id: AgentId,
    pub timestamp: DateTime<Utc>,
    pub task_id: Option<TaskId>,
    pub group_id: Option<GroupId>,

    // State at decision time
    pub agent_state: AgentDecisionState,
    pub world_state: WorldDecisionState,
    pub task_context: Option<TaskDecisionContext>,

    // Decision process
    pub candidates: Vec<ActionCandidate>,
    pub selected_action: Option<SelectedAction>,
    pub utility_scores: Vec<UtilityScore>,
    pub risk_assessment: RiskAssessment,

    // Safety validation
    pub safety_check: SafetyCheckResult,

    // Execution
    pub execution_result: Option<ExecutionResult>,

    // AI involvement
    pub ai_involvement: Option<AiInvolvement>,

    // Outcome
    pub outcome: Option<DecisionOutcome>,
}

/// Agent state at decision time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentDecisionState {
    pub health: f32,
    pub max_health: f32,
    pub hunger: f32,
    pub max_hunger: f32,
    pub position: WorldPosition,
    pub equipment_durability_avg: Option<f32>,
    pub inventory_fullness: f32,
    pub active_threats: u32,
    pub current_task: Option<String>,
    pub status: AgentStatus,
}

/// World state at decision time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldDecisionState {
    pub nearby_hostile_mobs: u32,
    pub nearby_neutral_mobs: u32,
    pub nearby_players: u32,
    pub light_level: u8,
    pub weather: String,
    pub time_of_day: u64,
    pub biome: String,
}

/// Task context at decision time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskDecisionContext {
    pub task_objective: String,
    pub task_progress: f32,
    pub task_priority: Priority,
    pub time_remaining_ms: Option<u64>,
    pub dependencies_met: bool,
    pub required_capabilities: Vec<Capability>,
}

/// Action candidate considered during decision.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionCandidate {
    pub action_id: String,
    pub action_type: String,
    pub description: String,
    pub preconditions: Vec<String>,
    pub expected_outcome: String,
    pub estimated_cost: f32,
    pub estimated_risk: f32,
    pub required_capabilities: Vec<Capability>,
    pub timeout_ms: u64,
    pub source: ActionSource,
}

/// Source of action candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionSource {
    BehaviorTree,
    UtilityAI,
    FSM,
    LLMPlanner,
    Reflex,
    Handoff,
    HelpRequest,
    Manual,
}

/// Selected action with reasoning.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectedAction {
    pub action_id: String,
    pub action_type: String,
    pub reason: Vec<String>,
    pub confidence: f32,
    pub risk_level: RiskLevel,
    pub utility_score: f32,
}

/// Utility score for a candidate.
#[derive(Debug, Clone, Serialize, Deserialize)]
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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessment {
    pub overall_risk: RiskLevel,
    pub health_risk: f32,
    pub threat_risk: f32,
    pub environmental_risk: f32,
    pub resource_risk: f32,
    pub task_risk: f32,
    pub factors: Vec<RiskFactor>,
}

/// Risk factor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskFactor {
    pub name: String,
    pub level: RiskLevel,
    pub description: String,
    pub mitigation: Option<String>,
}

/// Risk level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RiskLevel {
    None = 0,
    Low = 1,
    Moderate = 2,
    High = 3,
    Critical = 4,
}

/// Safety check result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyCheckResult {
    pub passed: bool,
    pub checks: Vec<SafetyCheck>,
    pub rejection_reason: Option<String>,
}

/// Individual safety check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyCheck {
    pub name: String,
    pub passed: bool,
    pub details: String,
}

/// Execution result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub success: bool,
    pub result_type: ExecutionResultType,
    pub duration_ms: u64,
    pub error: Option<String>,
    pub state_changes: Vec<StateChange>,
}

/// Execution result type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionResultType {
    Success,
    PartialSuccess,
    Failed,
    TimedOut,
    Cancelled,
    RejectedByPolicy,
}

/// State change from action execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateChange {
    pub property: String,
    pub old_value: serde_json::Value,
    pub new_value: serde_json::Value,
}

/// AI involvement in decision.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiInvolvement {
    pub provider: String,
    pub model: String,
    pub request_type: AiRequestType,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub latency_ms: u64,
    pub fallback_used: bool,
    pub validation_passed: bool,
}

/// AI request type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AiRequestType {
    Planning,
    StrategySelection,
    SituationAnalysis,
    KnowledgeQuery,
    Custom,
}

/// Decision outcome.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionOutcome {
    pub success: bool,
    pub lessons_learned: Vec<String>,
    pub experience_id: Option<ExperienceId>,
    pub knowledge_updated: bool,
    pub strategy_updated: bool,
}

/// Decision trace store.
pub struct DecisionTraceStore {
    traces: RwLock<VecDeque<DecisionTrace>>,
    max_traces: usize,
    by_agent: RwLock<HashMap<AgentId, Vec<Uuid>>>,
    by_task: RwLock<HashMap<TaskId, Vec<Uuid>>>,
}

impl DecisionTraceStore {
    pub fn new(max_traces: usize) -> Self {
        Self {
            traces: RwLock::new(VecDeque::with_capacity(max_traces)),
            max_traces,
            by_agent: RwLock::new(HashMap::new()),
            by_task: RwLock::new(HashMap::new()),
        }
    }

    pub fn add(&self, trace: DecisionTrace) {
        let trace_id = trace.trace_id;
        let agent_id = trace.agent_id;
        let task_id = trace.task_id;

        // Add to main store
        let mut traces = self.traces.write();
        if traces.len() >= self.max_traces {
            if let Some(old) = traces.pop_front() {
                self.remove_from_index(&old);
            }
        }
        traces.push_back(trace);

        // Update indexes
        self.by_agent.write().entry(agent_id).or_default().push(trace_id);
        if let Some(task_id) = task_id {
            self.by_task.write().entry(task_id).or_default().push(trace_id);
        }
    }

    fn remove_from_index(&self, trace: &DecisionTrace) {
        if let Some(list) = self.by_agent.write().get_mut(&trace.agent_id) {
            list.retain(|id| *id != trace.trace_id);
        }
        if let Some(task_id) = trace.task_id {
            if let Some(list) = self.by_task.write().get_mut(&task_id) {
                list.retain(|id| *id != trace.trace_id);
            }
        }
    }

    pub fn get(&self, trace_id: &Uuid) -> Option<DecisionTrace> {
        self.traces.read().iter().find(|t| t.trace_id == *trace_id).cloned()
    }

    pub fn get_by_agent(&self, agent_id: &AgentId, limit: usize) -> Vec<DecisionTrace> {
        self.by_agent.read()
            .get(agent_id)
            .map(|ids| {
                ids.iter()
                    .rev()
                    .take(limit)
                    .filter_map(|id| self.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn get_by_task(&self, task_id: &TaskId, limit: usize) -> Vec<DecisionTrace> {
        self.by_task.read()
            .get(task_id)
            .map(|ids| {
                ids.iter()
                    .rev()
                    .take(limit)
                    .filter_map(|id| self.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn recent(&self, limit: usize) -> Vec<DecisionTrace> {
        self.traces.read()
            .iter()
            .rev()
            .take(limit)
            .cloned()
            .collect()
    }

    pub fn count(&self) -> usize {
        self.traces.read().len()
    }

    pub fn clear(&self) {
        self.traces.write().clear();
        self.by_agent.write().clear();
        self.by_task.write().clear();
    }
}

/// Global decision trace store.
static GLOBAL_DECISION_STORE: once_cell::sync::Lazy<Arc<DecisionTraceStore>> = once_cell::sync::Lazy::new(|| {
    Arc::new(DecisionTraceStore::new(10000))
});

/// Get the global decision trace store.
pub fn global_decision_store() -> Arc<DecisionTraceStore> {
    GLOBAL_DECISION_STORE.clone()
}

/// Record a decision trace.
pub fn record_decision_trace(trace: DecisionTrace) {
    global_decision_store().add(trace);
}

/// Build a decision trace from components.
pub struct DecisionTraceBuilder {
    trace: DecisionTrace,
}

impl DecisionTraceBuilder {
    pub fn new(agent_id: AgentId, decision_id: DecisionId) -> Self {
        Self {
            trace: DecisionTrace {
                trace_id: Uuid::new_v4(),
                decision_id,
                agent_id,
                timestamp: Utc::now(),
                task_id: None,
                group_id: None,
                agent_state: AgentDecisionState {
                    health: 0.0,
                    max_health: 0.0,
                    hunger: 0.0,
                    max_hunger: 0.0,
                    position: WorldPosition::default(),
                    equipment_durability_avg: None,
                    inventory_fullness: 0.0,
                    active_threats: 0,
                    current_task: None,
                    status: AgentStatus::Active,
                },
                world_state: WorldDecisionState {
                    nearby_hostile_mobs: 0,
                    nearby_neutral_mobs: 0,
                    nearby_players: 0,
                    light_level: 15,
                    weather: "clear".to_string(),
                    time_of_day: 0,
                    biome: "unknown".to_string(),
                },
                task_context: None,
                candidates: Vec::new(),
                selected_action: None,
                utility_scores: Vec::new(),
                risk_assessment: RiskAssessment {
                    overall_risk: RiskLevel::None,
                    health_risk: 0.0,
                    threat_risk: 0.0,
                    environmental_risk: 0.0,
                    resource_risk: 0.0,
                    task_risk: 0.0,
                    factors: Vec::new(),
                },
                safety_check: SafetyCheckResult {
                    passed: true,
                    checks: Vec::new(),
                    rejection_reason: None,
                },
                execution_result: None,
                ai_involvement: None,
                outcome: None,
            },
        }
    }

    pub fn task_id(mut self, task_id: TaskId) -> Self {
        self.trace.task_id = Some(task_id);
        self
    }

    pub fn group_id(mut self, group_id: GroupId) -> Self {
        self.trace.group_id = Some(group_id);
        self
    }

    pub fn agent_state(mut self, state: AgentDecisionState) -> Self {
        self.trace.agent_state = state;
        self
    }

    pub fn world_state(mut self, state: WorldDecisionState) -> Self {
        self.trace.world_state = state;
        self
    }

    pub fn task_context(mut self, context: TaskDecisionContext) -> Self {
        self.trace.task_context = Some(context);
        self
    }

    pub fn candidates(mut self, candidates: Vec<ActionCandidate>) -> Self {
        self.trace.candidates = candidates;
        self
    }

    pub fn selected_action(mut self, action: SelectedAction) -> Self {
        self.trace.selected_action = Some(action);
        self
    }

    pub fn utility_scores(mut self, scores: Vec<UtilityScore>) -> Self {
        self.trace.utility_scores = scores;
        self
    }

    pub fn risk_assessment(mut self, assessment: RiskAssessment) -> Self {
        self.trace.risk_assessment = assessment;
        self
    }

    pub fn safety_check(mut self, check: SafetyCheckResult) -> Self {
        self.trace.safety_check = check;
        self
    }

    pub fn execution_result(mut self, result: ExecutionResult) -> Self {
        self.trace.execution_result = Some(result);
        self
    }

    pub fn ai_involvement(mut self, involvement: AiInvolvement) -> Self {
        self.trace.ai_involvement = Some(involvement);
        self
    }

    pub fn outcome(mut self, outcome: DecisionOutcome) -> Self {
        self.trace.outcome = Some(outcome);
        self
    }

    pub fn build(self) -> DecisionTrace {
        self.trace
    }

    pub fn record(self) {
        record_decision_trace(self.build());
    }
}