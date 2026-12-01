//! Assistance dispatch for sending help requests.

use sena_core::identity::{HelpRequestId, AgentId, GroupId};
use sena_core::event::{HelpType, Urgency, WorldPosition};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;

/// Assistance dispatcher.
pub struct AssistanceDispatcher {
    // Dispatches help requests to agents
}

impl AssistanceDispatcher {
    pub fn new() -> Self {
        Self {}
    }

    /// Dispatch help request to best helpers.
    pub async fn dispatch(
        &self,
        request_id: &HelpRequestId,
        request: &sena_core::event::HelpRequest,
        helpers: &[sena_core::assistance::matching::HelperMatch],
        group_state: Option<&sena_core::state::GroupState>,
    ) -> Result<Vec<AgentId>, CoreError> {
        let mut dispatched = Vec::new();

        // Determine how many helpers needed
        let needed = match request.help_type {
            sena_core::event::HelpType::CombatSupport => 2,
            sena_core::event::HelpType::Rescue => 3,
            sena_core::event::HelpType::MedicalSupport => 1,
            _ => 1,
        };

        for helper in helpers.iter().take(needed) {
            // Send help request to helper
            // In real implementation, would send via group communication
            dispatched.push(helper.agent_id);
        }

        Ok(dispatched)
    }

    /// Send help offer to agent.
    pub async fn send_offer(
        &self,
        agent_id: &AgentId,
        request_id: &HelpRequestId,
        request: &sena_core::event::HelpRequest,
    ) -> Result<bool, CoreError> {
        // In real implementation, send via group communication
        // For now, return true
        Ok(true)
    }

    /// Notify requester of helper acceptance.
    pub async fn notify_accepted(
        &self,
        requester: &sena_core::identity::AgentId,
        request_id: &HelpRequestId,
        helper: &AgentId,
    ) -> Result<(), CoreError> {
        // Send notification
        Ok(())
    }
}

impl Default for AssistanceDispatcher {
    fn default() -> Self {
        Self::new()
    }
}