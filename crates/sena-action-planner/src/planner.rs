//! Action planner for converting decisions into execution plans.

use std::collections::HashMap;
use std::sync::Arc;
use sena_core::identity::{AgentId, TaskId, ActionId, CorrelationId};
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::event::WorldPosition;
use sena_core::error::CoreError;
use sena_decision::{DecisionEngine, DecisionResult, SelectedAction};
use sena_safety::SafetyGate;
use sena_risk::RiskEvaluator;
use sena_observability::ComponentLogger;

/// Action planner for creating executable action plans from decisions.
pub struct ActionPlanner {
    decision_engine: Arc<DecisionEngine>,
    safety_gate: Arc<SafetyGate>,
    risk_evaluator: Arc<tokio::sync::RwLock<RiskEvaluator>>,
    config: PlannerConfig,
    logger: ComponentLogger,
}

/// Planner configuration.
#[derive(Debug, Clone)]
pub struct PlannerConfig {
    pub max_plan_steps: usize,
    pub plan_timeout_secs: u64,
    pub enable_risk_check: bool,
    pub enable_safety_check: bool,
    pub max_retries: u32,
}

impl Default for PlannerConfig {
    fn default() -> Self {
        Self {
            max_plan_steps: 20,
            plan_timeout_secs: 300,
            enable_risk_check: true,
            enable_safety_check: true,
            max_retries: 3,
        }
    }
}

impl ActionPlanner {
    pub fn new(
        decision_engine: Arc<DecisionEngine>,
        safety_gate: Arc<SafetyGate>,
        risk_evaluator: Arc<tokio::sync::RwLock<RiskEvaluator>>,
        config: PlannerConfig,
    ) -> Self {
        Self {
            decision_engine,
            safety_gate,
            risk_evaluator,
            config,
            logger: ComponentLogger::new("action-planner"),
        }
    }

    /// Create an action plan for a task.
    pub async fn create_plan(
        &self,
        agent_id: AgentId,
        task_id: TaskId,
        agent_state: &AgentLocalState,
    ) -> Result<ActionPlan, CoreError> {
        self.logger.info("Creating action plan", &[
            ("agent_id", &agent_id.to_string()),
            ("task_id", &task_id.to_string()),
        ]);

        // Get decision from decision engine
        let decision = self.decision_engine.decide(
            agent_id,
            Some(task_id),
            agent_state,
            &WorldState::from_agent_state(agent_state),
            &[],
        ).await?;

        if decision.selected_action.is_none() {
            return Err(CoreError::NoValidActions);
        }

        let selected = decision.selected_action.unwrap();

        // Evaluate risk if enabled
        let risk_assessment = if self.config.enable_risk_check {
            let mut evaluator = self.risk_evaluator.write().await;
            Some(evaluator.evaluate(
                agent_state,
                &selected.action_type,
                selected.target.as_deref(),
                &selected.parameters,
            ).await?)
        } else {
            None
        };

        // Safety check if enabled
        let safety_result = if self.config.enable_safety_check {
            Some(self.safety_gate.check(
                agent_id,
                Some(task_id),
                ActionId::new(),
                &selected.action_type,
                selected.target.as_deref(),
                selected.parameters.clone(),
                agent_state,
            ).await)
        } else {
            None
        };

        // Check if action is allowed
        if let Some(safety) = &safety_result {
            if !safety.passed {
                return Err(CoreError::SafetyGateRejected {
                    reason: safety.rejection_reason.clone().unwrap_or_default(),
                });
            }
        }

        // Create action plan
        let plan = ActionPlan {
            plan_id: uuid::Uuid::new_v4(),
            task_id,
            agent_id,
            action: selected.clone(),
            risk_assessment,
            safety_result,
            steps: vec![ActionStep {
                step_id: 1,
                action_id: selected.action_id.clone(),
                action_type: selected.action_type.clone(),
                target: selected.target.clone(),
                parameters: selected.parameters.clone(),
                estimated_duration_ms: self.estimate_duration(&selected.action_type),
                timeout_ms: 30000,
                preconditions: selected.reason.clone(),
                expected_outcome: format!("Execute {}", selected.action_type),
                retry_count: 0,
                max_retries: self.config.max_retries,
            }],
            status: PlanStatus::Pending,
            created_at: chrono::Utc::now(),
            timeout_at: chrono::Utc::now() + chrono::Duration::seconds(self.config.plan_timeout_secs as i64),
        };

        Ok(plan)
    }

    fn estimate_duration(&self, action_type: &str) -> u64 {
        match action_type {
            "move" | "move_to" => 10000,
            "mine_block" => 5000,
            "chop_tree" => 10000,
            "dig" => 3000,
            "craft_item" => 2000,
            "smelt_item" => 30000,
            "eat_food" => 2000,
            "heal" => 2000,
            "attack_entity" => 5000,
            "retreat" => 10000,
            "deposit_items" => 3000,
            "send_chat" => 1000,
            "request_help" => 2000,
            "offer_help" => 2000,
            "request_handoff" => 5000,
            "wait" => 5000,
            "follow_path" => 30000,
            _ => 10000,
        }
    }
}

/// Action plan.
#[derive(Debug, Clone)]
pub struct ActionPlan {
    pub plan_id: uuid::Uuid,
    pub task_id: TaskId,
    pub agent_id: AgentId,
    pub action: SelectedAction,
    pub risk_assessment: Option<sena_risk::RiskAssessment>,
    pub safety_result: Option<sena_safety::gate::SafetyCheckResult>,
    pub steps: Vec<ActionStep>,
    pub status: PlanStatus,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub timeout_at: chrono::DateTime<chrono::Utc>,
}

/// Action plan step.
#[derive(Debug, Clone)]
pub struct ActionStep {
    pub step_id: usize,
    pub action_id: String,
    pub action_type: String,
    pub target: Option<String>,
    pub parameters: serde_json::Value,
    pub estimated_duration_ms: u64,
    pub timeout_ms: u64,
    pub preconditions: Vec<String>,
    pub expected_outcome: String,
    pub retry_count: u32,
    pub max_retries: u32,
}

/// Plan status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanStatus {
    Pending,
    Executing,
    Completed,
    Failed,
    Cancelled,
    Timeout,
}

/// World state for planning.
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
    pub position: WorldPosition,
    pub is_hostile: bool,
    pub distance: f64,
}

/// Block info.
#[derive(Debug, Clone)]
pub struct BlockInfo {
    pub position: WorldPosition,
    pub block_type: String,
    pub is_solid: bool,
    pub distance: f64,
}