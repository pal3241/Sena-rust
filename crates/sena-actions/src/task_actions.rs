//! Task coordination actions.

use async_trait::async_trait;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_client::adapter::MinecraftClientAdapter;
use crate::executor::{Action, ActionContext, ActionResult, ActionResultType, StateChange};

/// Wait action.
pub struct WaitAction;

impl WaitAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for WaitAction {
    fn action_id(&self) -> &str { "wait" }

    fn required_capabilities(&self) -> Vec<Capability> { vec![] }

    fn preconditions(&self, _state: &AgentLocalState) -> Vec<String> { vec![] }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let duration = context.parameters.get("duration")
            .and_then(|v| v.as_u64())
            .unwrap_or(5);

        tokio::time::sleep(std::time::Duration::from_secs(duration)).await;

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Waited for {} seconds", duration),
            state_changes: vec![],
            duration: std::time::Duration::from_secs(duration),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.0,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(300)
    }
}

/// Follow path action.
pub struct FollowPathAction;

impl FollowPathAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for FollowPathAction {
    fn action_id(&self) -> &str { "follow_path" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::Pathfind, Capability::Walk]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "has_active_path".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        // In real implementation, use path follower
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: "Following path".to_string(),
            state_changes: vec![],
            duration: std::time::Duration::default(),
            items_gained: Default::default(),
            items_lost: Default::default(),
            experience_gained: 0.5,
        })
    }

    fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(300)
    }
}