//! Gathering actions.

use async_trait::async_trait;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_client::adapter::MinecraftClientAdapter;
use crate::executor::{Action, ActionContext, ActionResult, ActionResultType, StateChange};

/// Chop tree action.
pub struct ChopTreeAction;

impl ChopTreeAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for ChopTreeAction {
    fn action_id(&self) -> &str { "chop_tree" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::ChopWood]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "has_axe".to_string(), "inventory_not_full".to_string(), "tree_in_range".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let position = context.parameters.get("position")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(sena_core::event::WorldPosition::default);

        // In real implementation, find and chop all logs in tree
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Chopped tree at {:?}", position),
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

/// Dig action.
pub struct DigAction;

impl DigAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for DigAction {
    fn action_id(&self) -> &str { "dig" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::DigDirt]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "has_shovel".to_string(), "inventory_not_full".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let position = context.parameters.get("position")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(sena_core::event::WorldPosition::default);

        context.client.action_executor().mine_block(position).await?;

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Dug block at {:?}", position),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.3,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(30)
    }
}

/// Gather plants action.
pub struct GatherPlantsAction;

impl GatherPlantsAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for GatherPlantsAction {
    fn action_id(&self) -> &str { "gather_plants" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::GatherPlants]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "inventory_not_full".to_string(), "plants_in_range".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let position = context.parameters.get("position")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(sena_core::event::WorldPosition::default);

        let plant_type = context.parameters.get("plant_type")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Gathered {} at {:?}", plant_type, position),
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

/// Farm crops action.
pub struct FarmCropsAction;

impl FarmCropsAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for FarmCropsAction {
    fn action_id(&self) -> &str { "farm_crops" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::FarmCrops]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "has_hoe".to_string(), "farmland_in_range".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let position = context.parameters.get("position")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(sena_core::event::WorldPosition::default);

        let crop_type = context.parameters.get("crop_type")
            .and_then(|v| v.as_str())
            .unwrap_or("wheat");

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Farmed {} at {:?}", crop_type, position),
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