//! Crafting actions.

use async_trait::async_trait;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_client::adapter::MinecraftClientAdapter;
use crate::executor::{Action, ActionContext, ActionResult, ActionResultType, StateChange};

/// Craft item action.
pub struct CraftItemAction;

impl CraftItemAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for CraftItemAction {
    fn action_id(&self) -> &str { "craft_item" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::CraftTools]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "near_crafting_table".to_string(), "has_ingredients".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let recipe = context.parameters.get("recipe")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");

        let count = context.parameters.get("count")
            .and_then(|v| v.as_u64())
            .unwrap_or(1) as u32;

        context.client.action_executor().craft(recipe, count).await?;

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Crafted {}x {}", count, recipe),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.5,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(30)
    }
}

/// Smelt item action.
pub struct SmeltItemAction;

impl SmeltItemAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for SmeltItemAction {
    fn action_id(&self) -> &str { "smelt_item" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::AutoSmelt]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "near_furnace".to_string(), "has_fuel".to_string(), "has_input".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let input = context.parameters.get("input")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");

        let count = context.parameters.get("count")
            .and_then(|v| v.as_u64())
            .unwrap_or(1) as u32;

        // In real implementation, interact with furnace
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Smelted {}x {}", count, input),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 1.0,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(60)
    }
}

/// Repair item action.
pub struct RepairItemAction;

impl RepairItemAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for RepairItemAction {
    fn action_id(&self) -> &str { "repair_item" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::RepairItems]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "near_anvil".to_string(), "has_damaged_item".to_string(), "has_repair_material".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let item = context.parameters.get("item")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Repaired {}", item),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.5,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(30)
    }
}