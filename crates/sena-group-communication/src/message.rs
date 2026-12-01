//! Group communication messages.

use std::collections::HashMap;
use sena_core::identity::{MessageId, AgentId, GroupId, SwarmId, CorrelationId};
use sena_core::event::MessageType;
use sena_core::error::CoreError;

/// Group message.
#[derive(Debug, Clone)]
pub struct GroupMessage {
    pub message_id: MessageId,
    pub sender: AgentId,
    pub target: MessageTarget,
    pub message_type: MessageType,
    pub payload: serde_json::Value,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub correlation_id: Option<CorrelationId>,
    pub priority: MessagePriority,
    pub headers: HashMap<String, String>,
}

/// Message target.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MessageTarget {
    Individual(sena_core::identity::AgentId),
    Group(sena_core::identity::GroupId),
    Swarm(sena_core::identity::SwarmId),
    Hive,
    Broadcast,
}

/// Message priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MessagePriority {
    Low = 1,
    Normal = 2,
    High = 3,
    Critical = 4,
}

impl GroupMessage {
    pub fn new(
        sender: sena_core::identity::AgentId,
        target: MessageTarget,
        message_type: MessageType,
        payload: serde_json::Value,
    ) -> Self {
        Self {
            message_id: MessageId::new(),
            sender,
            target,
            message_type,
            payload,
            timestamp: chrono::Utc::now(),
            correlation_id: None,
            priority: MessagePriority::Normal,
            headers: HashMap::new(),
        }
    }

    pub fn with_correlation(mut self, correlation_id: CorrelationId) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }

    pub fn with_priority(mut self, priority: MessagePriority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_header(mut self, key: String, value: String) -> Self {
        self.headers.insert(key, value);
        self
    }
}