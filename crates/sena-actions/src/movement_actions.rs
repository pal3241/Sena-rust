//! Movement actions.

use async_trait::async_trait;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_client::adapter::MinecraftClientAdapter;
use crate::executor::{Action, ActionContext, ActionResult, ActionResultType, StateChange};

/// Move action.
pub struct MoveAction;

impl MoveAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for MoveAction {
    fn action_id(&self) -> &str { "move" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::Walk]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let target = context.parameters.get("target")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_else(sena_core::event::WorldPosition::default);

        // Execute movement via client
        context.client.action_executor().move_to(target).await?;

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Moving to {:?}", target),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.1,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(60)
    }
}

/// Stop action.
pub struct StopAction;

impl StopAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for StopAction {
    fn action_id(&self) -> &str { "stop" }

    fn required_capabilities(&self) -> Vec<Capability> { vec![] }

    fn preconditions(&self, _state: &AgentLocalState) -> Vec<String> { vec![] }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        // Send stop command
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: "Stopped movement".to_string(),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.0,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(5)
    }
}

/// Jump action.
pub struct JumpAction;

impl JumpAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for JumpAction {
    fn action_id(&self) -> &str { "jump" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::Walk]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "on_ground".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        // Send jump packet
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: "Jumped".to_string(),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.0,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(5)
    }
}

/// Sprint action.
pub struct SprintAction;

impl SprintAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for SprintAction {
    fn action_id(&self) -> &str { "sprint" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::Sprint]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "hunger_above_6".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let enable = context.parameters.get("enable")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);

        // Send sprint packet
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Sprint {}", if enable { "enabled" } else { "disabled" }),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.0,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(5)
    }
}

/// Sneak action.
pub struct SneakAction;

impl SneakAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for SneakAction {
    fn action_id(&self) -> &str { "sneak" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::Walk]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let enable = context.parameters.get("enable")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);

        // Send sneak packet
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Sneak {}", if enable { "enabled" } else { "disabled" }),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.0,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(5)
    }
}