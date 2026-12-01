//! Survival actions.

use async_trait::async_trait;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_client::adapter::MinecraftClientAdapter;
use crate::executor::{Action, ActionContext, ActionResult, ActionResultType, StateChange};

/// Eat food action.
pub struct EatFoodAction;

impl EatFoodAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for EatFoodAction {
    fn action_id(&self) -> &str { "eat_food" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::ManageHunger]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "hungry".to_string(), "has_food".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let food_item = context.parameters.get("food_item")
            .and_then(|v| v.as_str())
            .unwrap_or("bread");

        // In real implementation, select food in hotbar and use
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Ate {}", food_item),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.1,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(10)
    }
}

/// Heal action.
pub struct HealAction;

impl HealAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for HealAction {
    fn action_id(&self) -> &str { "heal" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::ManageHealth]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "injured".to_string(), "has_healing".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let method = context.parameters.get("method")
            .and_then(|v| v.as_str())
            .unwrap_or("food");

        // In real implementation, use healing item (food, potion, golden apple, etc.)
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Healed using {}", method),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.2,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(10)
    }
}

/// Find shelter action.
pub struct FindShelterAction;

impl FindShelterAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for FindShelterAction {
    fn action_id(&self) -> &str { "find_shelter" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::FindShelter, Capability::Pathfind]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "exposed_to_danger".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let position = context.parameters.get("position")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(|| {
                // Find nearby cave or build shelter
                sena_core::event::WorldPosition::default()
            });

        context.client.action_executor().move_to(position).await?;

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Moving to shelter at {:?}", position),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.5,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(60)
    }
}