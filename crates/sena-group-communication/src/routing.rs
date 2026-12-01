//! Message routing for group communication.

use std::collections::HashMap;
use sena_core::identity::{MessageId, AgentId, GroupId, SwarmId};
use sena_core::group_communication::message::{GroupMessage, MessageTarget, MessagePriority};
use sena_core::state::GroupState;
use sena_core::error::CoreError;

/// Message router for group communication.
pub struct MessageRouter {
    group_subscriptions: HashMap<GroupId, Vec<AgentId>>,
    swarm_subscriptions: HashMap<SwarmId, Vec<GroupId>>,
    agent_endpoints: HashMap<AgentId, MessageEndpoint>,
}

/// Message endpoint for delivery.
#[derive(Debug, Clone)]
pub struct MessageEndpoint {
    pub agent_id: sena_core::identity::AgentId,
    pub endpoint_type: EndpointType,
    pub address: String,
}

/// Endpoint type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointType {
    Local,
    Network,
    Chat,
}

impl MessageRouter {
    pub fn new() -> Self {
        Self {
            group_subscriptions: HashMap::new(),
            swarm_subscriptions: HashMap::new(),
            agent_endpoints: HashMap::new(),
        }
    }

    /// Subscribe agent to group.
    pub fn subscribe_agent(&mut self, group_id: &sena_core::identity::GroupId, agent_id: sena_core::identity::AgentId) {
        self.group_subscriptions.entry(*group_id).or_default().push(agent_id);
    }

    /// Unsubscribe agent from group.
    pub fn unsubscribe_agent(&mut self, group_id: &sena_core::identity::GroupId, agent_id: &sena_core::identity::AgentId) {
        if let Some(agents) = self.group_subscriptions.get_mut(group_id) {
            agents.retain(|a| *a != agent_id);
        }
    }

    /// Register agent endpoint.
    pub fn register_endpoint(&mut self, endpoint: MessageEndpoint) {
        self.agent_endpoints.insert(endpoint.agent_id, endpoint);
    }

    /// Route message to targets.
    pub fn route(&self, message: &GroupMessage) -> Result<Vec<sena_core::identity::AgentId>, CoreError> {
        let mut recipients = Vec::new();

        match &message.target {
            MessageTarget::Individual(agent_id) => {
                recipients.push(*agent_id);
            }
            MessageTarget::Group(group_id) => {
                if let Some(agents) = self.group_subscriptions.get(group_id) {
                    recipients.extend(agents.iter().copied());
                }
            }
            MessageTarget::Swarm(swarm_id) => {
                // Would need swarm to group mapping
            }
            MessageTarget::Hive => {
                // Send to all agents
                recipients.extend(self.agent_endpoints.keys().copied());
            }
            MessageTarget::Broadcast => {
                recipients.extend(self.agent_endpoints.keys().copied());
            }
        }

        // Remove sender from recipients
        recipients.retain(|id| *id != message.sender);

        Ok(recipients)
    }

    /// Get endpoints for agents.
    pub fn get_endpoints(&self, agent_ids: &[sena_core::identity::AgentId]) -> Vec<MessageEndpoint> {
        agent_ids.iter()
            .filter_map(|id| self.agent_endpoints.get(id).cloned())
            .collect()
    }
}

impl Default for MessageRouter {
    fn default() -> Self {
        Self::new()
    }
}