//! Mining actions.

use async_trait::async_trait;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_client::adapter::MinecraftClientAdapter;
use crate::executor::{Action, ActionContext, ActionResult, ActionResultType, StateChange};

/// Mine block action.
pub struct MineBlockAction;

impl MineBlockAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for MineBlockAction {
    fn action_id(&self) -> &str { "mine_block" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::MineStone]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "has_pickaxe".to_string(), "target_in_range".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let position = context.parameters.get("position")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(sena_core::event::WorldPosition::default);

        // Execute mining via client
        context.client.action_executor().mine_block(position).await?;

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Mined block at {:?}", position),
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

/// Mine vein action - mine all connected blocks of same type.
pub struct MineVeinAction;

impl MineVeinAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for MineVeinAction {
    fn action_id(&self) -> &str { "mine_vein" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::MineStone, Capability::Pathfind]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "has_pickaxe".to_string(), "inventory_not_full".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let position = context.parameters.get("position")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(sena_core::event::WorldPosition::default);

        let block_type = context.parameters.get("block_type")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");

        // In real implementation, find and mine all connected blocks
        context.client.action_executor().mine_block(position).await?;

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Mined {} vein starting at {:?}", block_type, position),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 2.0,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(120)
    }
}

/// Collect drops action.
pub struct CollectDropsAction;

impl CollectDropsAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for CollectDropsAction {
    fn action_id(&self) -> &str { "collect_drops" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::Walk]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "inventory_not_full".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let radius = context.parameters.get("radius")
            .and_then(|v| v.as_f64())
            .unwrap_or(3.0);

        // In real implementation, find and collect nearby dropped items
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Collected drops within {:.1} blocks", radius),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.2,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(30)
    }
}