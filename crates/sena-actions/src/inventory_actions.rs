//! Inventory actions.

use async_trait::async_trait;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_client::adapter::MinecraftClientAdapter;
use crate::executor::{Action, ActionContext, ActionResult, ActionResultType, StateChange};

/// Manage inventory action.
pub struct ManageInventoryAction;

impl ManageInventoryAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for ManageInventoryAction {
    fn action_id(&self) -> &str { "manage_inventory" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::ManageInventory]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let action = context.parameters.get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("sort");

        match action {
            "sort" => {
                context.client.action_executor().manage_inventory(
                    crate::adapter::InventoryAction::Sort
                ).await?;
            }
            "drop" => {
                let slot = context.parameters.get("slot")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u16;
                context.client.action_executor().manage_inventory(
                    crate::adapter::InventoryAction::DropSlot(slot)
                ).await?;
            }
            "move" => {
                let from = context.parameters.get("from")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u16;
                let to = context.parameters.get("to")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u16;
                let count = context.parameters.get("count")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(64) as u32;
                context.client.action_executor().manage_inventory(
                    crate::adapter::InventoryAction::MoveItem { from, to, count }
                ).await?;
            }
            _ => return Err(CoreError::InvalidInput { field: "action".to_string(), reason: "Unknown inventory action".to_string() }),
        }

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Inventory action: {}", action),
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

/// Deposit items action.
pub struct DepositItemsAction;

impl DepositItemsAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for DepositItemsAction {
    fn action_id(&self) -> &str { "deposit_items" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::ManageInventory, Capability::TransportItems]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "near_chest".to_string(), "inventory_not_empty".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let item_filter = context.parameters.get("item_filter")
            .and_then(|v| v.as_str())
            .unwrap_or("*");

        let keep_amount = context.parameters.get("keep_amount")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;

        // In real implementation, move items to chest
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Deposited items (filter: {}, keep: {})", item_filter, keep_amount),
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

/// Withdraw items action.
pub struct WithdrawItemsAction;

impl WithdrawItemsAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for WithdrawItemsAction {
    fn action_id(&self) -> &str { "withdraw_items" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::ManageInventory, Capability::TransportItems]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "near_chest".to_string(), "inventory_not_full".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let item = context.parameters.get("item")
            .and_then(|v| v.as_str())
            .unwrap_or("*");

        let amount = context.parameters.get("amount")
            .and_then(|v| v.as_u64())
            .unwrap_or(64) as u32;

        // In real implementation, move items from chest to inventory
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Withdrew {}x {}", amount, item),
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

/// Sort chest action.
pub struct SortChestAction;

impl SortChestAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for SortChestAction {
    fn action_id(&self) -> &str { "sort_chest" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::SortChests]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "near_chest".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        // In real implementation, sort chest contents
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: "Sorted chest".to_string(),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.1,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(30)
    }
}