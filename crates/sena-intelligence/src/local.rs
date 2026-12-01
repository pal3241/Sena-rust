//! Local intelligence - deterministic decision making without AI.

use sena_core::identity::{AgentId, TaskId};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;

/// Local intelligence coordinator.
pub struct LocalIntelligence {
    // In real implementation, this would coordinate FSM, Behavior Tree, Utility AI
}

impl LocalIntelligence {
    pub fn new() -> Self {
        Self {}
    }

    /// Run local intelligence cycle.
    pub async fn tick(
        &self,
        agent_id: AgentId,
        task_id: Option<TaskId>,
        agent_state: &AgentLocalState,
    ) -> Result<LocalIntelligenceResult, CoreError> {
        // This would coordinate:
        // 1. FSM state update
        // 2. Behavior tree execution
        // 3. Utility AI evaluation
        // 4. Reflex checks

        Ok(LocalIntelligenceResult {
            fsm_state: FSMState::Active,
            behavior_status: BehaviorStatus::Running,
            top_actions: vec![],
            reflex_triggered: None,
        })
    }
}

/// Local intelligence result.
#[derive(Debug, Clone)]
pub struct LocalIntelligenceResult {
    pub fsm_state: FSMState,
    pub behavior_status: BehaviorStatus,
    pub top_actions: Vec<ScoredAction>,
    pub reflex_triggered: Option<String>,
}

/// FSM state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FSMState {
    Initializing,
    Connecting,
    Idle,
    Active,
    Working,
    Responding,
    Recovering,
    Suspended,
    Stopping,
    Stopped,
    Failed,
    Combat,
    Following,
    Assisting,
    HandoffPending,
    Emergency,
}

/// Behavior status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BehaviorStatus {
    Running,
    Success,
    Failure,
    Cancelled,
}

/// Scored action.
#[derive(Debug, Clone)]
pub struct ScoredAction {
    pub action: String,
    pub score: f32,
    pub source: ActionSource,
}

/// Action source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionSource {
    FSM,
    BehaviorTree,
    UtilityAI,
    Reflex,
}

impl Default for LocalIntelligence {
    fn default() -> Self {
        Self::new()
    }
}