//! Communication actions.

use async_trait::async_trait;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_client::adapter::MinecraftClientAdapter;
use crate::executor::{Action, ActionContext, ActionResult, ActionResultType, StateChange};

/// Send chat action.
pub struct SendChatAction;

impl SendChatAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for SendChatAction {
    fn action_id(&self) -> &str { "send_chat" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::CommunicateChat]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let message = context.parameters.get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        if message.is_empty() {
            return Err(CoreError::InvalidInput { field: "message".to_string(), reason: "Message cannot be empty".to_string() });
        }

        context.client.action_executor().chat(message).await?;

        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Sent chat: {}", message),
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

/// Request help action.
pub struct RequestHelpAction;

impl RequestHelpAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for RequestHelpAction {
    fn action_id(&self) -> &str { "request_help" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::CommunicateChat]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "in_group".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let help_type = context.parameters.get("help_type")
            .and_then(|v| v.as_str())
            .unwrap_or("general");

        let description = context.parameters.get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("Need assistance");

        // In real implementation, send help request through group communication
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Requested {} help: {}", help_type, description),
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

/// Offer help action.
pub struct OfferHelpAction;

impl OfferHelpAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for OfferHelpAction {
    fn action_id(&self) -> &str { "offer_help" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::CommunicateChat]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "in_group".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let request_id = context.parameters.get("request_id")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        // In real implementation, send help offer through group communication
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Offered help for request {}", request_id),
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

/// Request handoff action.
pub struct RequestHandoffAction;

impl RequestHandoffAction {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Action for RequestHandoffAction {
    fn action_id(&self) -> &str { "request_handoff" }

    fn required_capabilities(&self) -> Vec<Capability> {
        vec![Capability::CommunicateChat]
    }

    fn preconditions(&self, state: &AgentLocalState) -> Vec<String> {
        vec!["alive".to_string(), "has_active_task".to_string(), "in_group".to_string()]
    }

    async fn execute(&self, context: &ActionContext) -> Result<ActionResult, CoreError> {
        let task_id = context.parameters.get("task_id")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        let target_agent = context.parameters.get("target_agent")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        // In real implementation, send handoff request through group communication
        Ok(ActionResult {
            success: true,
            result_type: ActionResultType::Success,
            message: format!("Requested handoff of task {} to {}", task_id, target_agent),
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