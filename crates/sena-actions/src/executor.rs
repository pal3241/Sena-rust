//! Action executor - coordinates action execution.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, TaskId, ActionId};
use sena_core::capability::Capability;
use sena_core::event::WorldPosition;
use sena_core::error::CoreError;
use sena_client::adapter::MinecraftClientAdapter;
use sena_core::state::AgentLocalState;
use crate::movement_actions::*;
use crate::mining_actions::*;
use crate::gathering_actions::*;
use crate::crafting_actions::*;
use crate::inventory_actions::*;
use crate::combat_actions::*;
use crate::survival_actions::*;
use crate::communication_actions::*;
use crate::task_actions::*;

/// Action executor for managing and executing actions.
pub struct ActionExecutor {
    client: Arc<MinecraftClientAdapter>,
    config: ExecutorConfig,
    action_registry: Arc<RwLock<HashMap<String, Box<dyn Action>>>>,
    execution_history: Arc<RwLock<Vec<ExecutionRecord>>>,
}

/// Executor configuration.
#[derive(Debug, Clone)]
pub struct ExecutorConfig {
    pub default_timeout: std::time::Duration,
    pub max_concurrent_actions: usize,
    pub retry_failed_actions: bool,
    pub max_retries: u32,
}

impl Default for ExecutorConfig {
    fn default() -> Self {
        Self {
            default_timeout: std::time::Duration::from_secs(30),
            max_concurrent_actions: 3,
            retry_failed_actions: true,
            max_retries: 2,
        }
    }
}

/// Action trait.
#[async_trait::async_trait]
pub trait Action: Send + Sync {
    fn action_id(&self) -> &str;
    fn required_capabilities(&self) -> Vec<Capability>;
    fn preconditions(&self, state: &AgentLocalState) -> Vec<String>;
    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError>;
    fn timeout(&self) -> std::time::Duration;
    fn can_interrupt(&self) -> bool { true }
}

/// Action execution context.
#[derive(Debug, Clone)]
pub struct ActionContext {
    pub agent_id: AgentId,
    pub task_id: Option<TaskId>,
    pub agent_state: AgentLocalState,
    pub client: Arc<MinecraftClientAdapter>,
    pub parameters: serde_json::Value,
}

/// Action result.
#[derive(Debug, Clone)]
pub struct ActionResult {
    pub success: bool,
    pub result_type: ActionResultType,
    pub message: String,
    pub state_changes: Vec<StateChange>,
    pub duration: std::time::Duration,
    pub items_gained: HashMap<String, u32>,
    pub items_lost: HashMap<String, u32>,
    pub experience_gained: f32,
}

/// Action result type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionResultType {
    Success,
    PartialSuccess,
    Failed,
    TimedOut,
    Cancelled,
    RejectedByPolicy,
}

/// State change.
#[derive(Debug, Clone)]
pub struct StateChange {
    pub property: String,
    pub old_value: serde_json::Value,
    pub new_value: serde_json::Value,
}

/// Execution record for history.
#[derive(Debug, Clone)]
pub struct ExecutionRecord {
    pub action_id: ActionId,
    pub agent_id: AgentId,
    pub task_id: Option<TaskId>,
    pub action_type: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub result: ActionResult,
    pub context: serde_json::Value,
}

impl ActionExecutor {
    pub fn new(client: Arc<MinecraftClientAdapter>, config: ExecutorConfig) -> Self {
        let mut executor = Self {
            client,
            config,
            action_registry: Arc::new(RwLock::new(HashMap::new())),
            execution_history: Arc::new(RwLock::new(Vec::new())),
        };

        // Register built-in actions
        executor.register_builtin_actions();
        executor
    }

    fn register_builtin_actions(&mut self) {
        // Movement actions
        self.register_action(Box::new(MoveAction::new()));
        self.register_action(Box::new(StopAction::new()));
        self.register_action(Box::new(JumpAction::new()));
        self.register_action(Box::new(SprintAction::new()));
        self.register_action(Box::new(SneakAction::new()));

        // Mining actions
        self.register_action(Box::new(MineBlockAction::new()));
        self.register_action(Box::new(MineVeinAction::new()));
        self.register_action(Box::new(CollectDropsAction::new()));

        // Gathering actions
        self.register_action(Box::new(ChopTreeAction::new()));
        self.register_action(Box::new(DigAction::new()));
        self.register_action(Box::new(GatherPlantsAction::new()));
        self.register_action(Box::new(FarmCropsAction::new()));

        // Crafting actions
        self.register_action(Box::new(CraftItemAction::new()));
        self.register_action(Box::new(SmeltItemAction::new()));
        self.register_action(Box::new(RepairItemAction::new()));

        // Inventory actions
        self.register_action(Box::new(ManageInventoryAction::new()));
        self.register_action(Box::new(DepositItemsAction::new()));
        self.register_action(Box::new(WithdrawItemsAction::new()));
        self.register_action(Box::new(SortChestAction::new()));

        // Combat actions
        self.register_action(Box::new(AttackEntityAction::new()));
        self.register_action(Box::new(BlockWithShieldAction::new()));
        self.register_action(Box::new(RetreatAction::new()));

        // Survival actions
        self.register_action(Box::new(EatFoodAction::new()));
        self.register_action(Box::new(HealAction::new()));
        self.register_action(Box::new(FindShelterAction::new()));

        // Communication actions
        self.register_action(Box::new(SendChatAction::new()));
        self.register_action(Box::new(RequestHelpAction::new()));
        self.register_action(Box::new(OfferHelpAction::new()));
        self.register_action(Box::new(RequestHandoffAction::new()));

        // Task actions
        self.register_action(Box::new(WaitAction::new()));
        self.register_action(Box::new(FollowPathAction::new()));
    }

    /// Register a custom action.
    pub fn register_action(&mut self, action: Box<dyn Action>) {
        let action_id = action.action_id().to_string();
        self.action_registry.write().insert(action_id, action);
    }

    /// Execute an action by ID.
    pub async fn execute(
        &self,
        agent_id: AgentId,
        task_id: Option<TaskId>,
        action_id: &str,
        parameters: serde_json::Value,
        agent_state: AgentLocalState,
    ) -> Result<ActionResult, CoreError> {
        let action = self.action_registry.read()
            .get(action_id)
            .ok_or_else(|| CoreError::ActionExecutionFailed {
                action: action_id.to_string(),
                reason: "Action not found".to_string(),
            })?;

        // Check preconditions
        let preconditions = action.preconditions(&agent_state);
        for precondition in preconditions {
            if !self.check_precondition(&agent_state, &precondition).await? {
                return Ok(ActionResult {
                    success: false,
                    result_type: ActionResultType::Failed,
                    message: format!("Precondition failed: {}", precondition),
                    state_changes: Vec::new(),
                    duration: std::time::Duration::default(),
                    items_gained: HashMap::new(),
                    items_lost: HashMap::new(),
                    experience_gained: 0.0,
                });
            }
        }

        // Check capabilities
        for capability in action.required_capabilities() {
            if !agent_state.capabilities.has(&capability) {
                return Ok(ActionResult {
                    success: false,
                    result_type: ActionResultType::RejectedByPolicy,
                    message: format!("Missing required capability: {:?}", capability),
                    state_changes: Vec::new(),
                    duration: std::time::Duration::default(),
                    items_gained: HashMap::new(),
                    items_lost: HashMap::new(),
                    experience_gained: 0.0,
                });
            }
        }

        // Create context
        let context = ActionContext {
            agent_id,
            task_id,
            agent_state,
            client: self.client.clone(),
            parameters,
        };

        // Execute with timeout
        let start = std::time::Instant::now();
        let timeout = action.timeout();

        let result = tokio::time::timeout(timeout, action.execute(&context)).await;

        let duration = start.elapsed();

        let result = match result {
            Ok(Ok(result)) => result,
            Ok(Err(e)) => ActionResult {
                success: false,
                result_type: ActionResultType::Failed,
                message: e.to_string(),
                state_changes: Vec::new(),
                duration,
                items_gained: HashMap::new(),
                items_lost: HashMap::new(),
                experience_gained: 0.0,
            },
            Err(_) => ActionResult {
                success: false,
                result_type: ActionResultType::TimedOut,
                message: format!("Action timed out after {:?}", timeout),
                state_changes: Vec::new(),
                duration,
                items_gained: HashMap::new(),
                items_lost: HashMap::new(),
                experience_gained: 0.0,
            },
        };

        // Record execution
        self.record_execution(ExecutionRecord {
            action_id: ActionId::new(),
            agent_id,
            task_id,
            action_type: action_id.to_string(),
            started_at: chrono::Utc::now() - chrono::Duration::from_std(duration).unwrap_or_default(),
            completed_at: Some(chrono::Utc::now()),
            result: result.clone(),
            context: serde_json::Value::Null,
        }).await;

        Ok(result)
    }

    async fn check_precondition(&self, state: &AgentLocalState, precondition: &str) -> Result<bool, CoreError> {
        match precondition {
            "alive" => Ok(state.is_alive()),
            "not_in_combat" => Ok(state.threat_level <= sena_core::state::ThreatLevel::Low),
            "has_food" => Ok(state.inventory.total_count(&sena_core::event::ItemIdentifier::minecraft("bread")) > 0
                || state.inventory.total_count(&sena_core::event::ItemIdentifier::minecraft("cooked_beef")) > 0
                || state.inventory.total_count(&sena_core::event::ItemIdentifier::minecraft("apple")) > 0),
            "inventory_not_full" => Ok(!state.inventory.is_full()),
            "has_pickaxe" => Ok(state.capabilities.has(&Capability::MineStone)),
            "has_axe" => Ok(state.capabilities.has(&Capability::ChopWood)),
            "has_shovel" => Ok(state.capabilities.has(&Capability::DigDirt)),
            _ => Ok(true),
        }
    }

    async fn record_execution(&self, record: ExecutionRecord) {
        let mut history = self.execution_history.write();
        history.push(record);

        // Keep only last 1000 records
        if history.len() > 1000 {
            history.remove(0);
        }
    }

    /// Get execution history.
    pub fn history(&self) -> Vec<ExecutionRecord> {
        self.execution_history.read().clone()
    }

    /// Get history for specific agent.
    pub fn agent_history(&self, agent_id: &AgentId) -> Vec<ExecutionRecord> {
        self.execution_history.read()
            .iter()
            .filter(|r| r.agent_id == *agent_id)
            .cloned()
            .collect()
    }
}