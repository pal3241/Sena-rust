//! Combat actions.

use async_trait::async_trait;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_client::adapter::MinecraftClientAdapter;
use crate::executor::{Action, ActionContext, ActionResult, ActionResultType, StateChange};

/// Attack entity action.
pub struct AttackEntityAction;

impl AttackEntityAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for AttackEntityAction {
    fn action_id(&self) -> &str { "attack_entity" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::MeleeCombat]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "has_weapon".to_string(), "target_in_range".to_string(), "combat_authorized".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let target_id = context.parameters.get("target_id")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;

        // In real implementation, get entity by ID and attack
        // context.client.action_executor().attack(target_entity).await?;

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Attacked entity {}", target_id),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 1.0,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(10)
    }
}

/// Block with shield action.
pub struct BlockWithShieldAction;

impl BlockWithShieldAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for BlockWithShieldAction {
    fn action_id(&self) -> &str { "block_with_shield" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::BlockWithShield]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "has_shield".to_string(), "under_attack".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        // Send use item (shield) packet
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: "Blocking with shield".to_string(),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.5,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(5)
    }
}

/// Retreat action.
pub struct RetreatAction;

impl RetreatAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for RetreatAction {
    fn action_id(&self) -> &str { "retreat" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::Walk, Capability::Pathfind]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "threat_detected".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let safe_position = context.parameters.get("safe_position")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(|| {
                // Find safe position away from threats
                sena_core::event::WorldPosition::default()
            });

        context.client.action_executor().move_to(safe_position).await?;

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Retreating to {:?}", safe_position),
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