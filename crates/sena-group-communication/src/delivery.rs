//! Message delivery for group communication.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{MessageId, AgentId};
use sena_core::group_communication::message::{GroupMessage, MessagePriority};
use sena_core::error::CoreError;

/// Message delivery manager.
pub struct MessageDelivery {
    pending: Arc<RwLock<HashMap<MessageId, PendingMessage>>>,
    delivery_callbacks: Arc<RwLock<HashMap<AgentId, Box<dyn DeliveryCallback + Send + Sync>>>>,
    config: DeliveryConfig,
}

/// Delivery configuration.
#[derive(Debug, Clone)]
pub struct DeliveryConfig {
    pub max_retries: u32,
    pub retry_delay_ms: u64,
    pub ack_timeout_ms: u64,
}

impl Default for DeliveryConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            retry_delay_ms: 1000,
            ack_timeout_ms: 5000,
        }
    }
}

/// Pending message.
#[derive(Debug, Clone)]
struct PendingMessage {
    message: GroupMessage,
    retries: u32,
    sent_at: chrono::DateTime<chrono::Utc>,
    ack_received: bool,
}

/// Delivery callback trait.
pub trait DeliveryCallback: Send + Sync {
    fn on_delivered(&self, message_id: &MessageId, recipient: &sena_core::identity::AgentId);
    fn on_failed(&self, message_id: &MessageId, recipient: &sena_core::identity::AgentId, error: &CoreError);
    fn on_ack(&self, message_id: &MessageId, recipient: &sena_core::identity::AgentId);
}

/// Default no-op callback.
pub struct DefaultCallback;

impl DeliveryCallback for DefaultCallback {
    fn on_delivered(&self, _message_id: &MessageId, _recipient: &sena_core::identity::AgentId) {}
    fn on_failed(&self, _message_id: &MessageId, _recipient: &sena_core::identity::AgentId, _error: &CoreError) {}
    fn on_ack(&self, _message_id: &MessageId, _recipient: &sena_core::identity::AgentId) {}
}

impl MessageDelivery {
    pub fn new(config: DeliveryConfig) -> Self {
        Self {
            pending: Arc::new(RwLock::new(HashMap::new())),
            delivery_callbacks: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    /// Send message with delivery guarantee.
    pub async fn send(&self, message: GroupMessage) -> Result<(), CoreError> {
        let pending = PendingMessage {
            message: message.clone(),
            retries: 0,
            sent_at: chrono::Utc::now(),
            ack_received: false,
        };

        self.pending.write().insert(message.message_id, pending);

        // In real implementation, would send via registered endpoints
        // For now, simulate delivery
        self.simulate_delivery(&message).await?;

        Ok(())
    }

    /// Register delivery callback for agent.
    pub fn register_callback(&self, agent_id: sena_core::identity::AgentId, callback: Box<dyn DeliveryCallback + Send + Sync>) {
        self.delivery_callbacks.write().insert(agent_id, callback);
    }

    /// Handle acknowledgment.
    pub async fn handle_ack(&self, message_id: &MessageId, recipient: &sena_core::identity::AgentId) -> Result<(), CoreError> {
        let mut pending = self.pending.write();
        if let Some(msg) = pending.get_mut(message_id) {
            msg.ack_received = true;
            // Notify callback
            if let Some(callback) = self.delivery_callbacks.read().get(recipient) {
                callback.on_ack(message_id, recipient);
            }
        }
        Ok(())
    }

    /// Retry failed deliveries.
    pub async fn retry_pending(&self) -> Result<(), CoreError> {
        let now = chrono::Utc::now();
        let timeout = chrono::Duration::milliseconds(self.config.ack_timeout_ms as i64);

        let mut to_retry = Vec::new();
        {
            let mut pending = self.pending.write();
            let expired: Vec<_> = pending.iter()
                .filter(|(_, p)| !p.ack_received && now - p.sent_at > timeout)
                .map(|(id, _)| *id)
                .collect();

            for id in expired {
                if let Some(p) = pending.get_mut(&id) {
                    if p.retries < self.config.max_retries {
                        p.retries += 1;
                        p.sent_at = now;
                        to_retry.push(p.message.clone());
                    } else {
                        // Max retries exceeded
                        let msg = p.message.clone();
                        pending.remove(&id);
                        // Notify callback of failure
                        if let Some(callback) = self.delivery_callbacks.read().get(&msg.sender) {
                            callback.on_failed(&id, &msg.sender, &CoreError::Timeout { operation: "message delivery".to_string() });
                        }
                    }
                }
            }
        }

        // Retry messages
        for message in to_retry {
            self.simulate_delivery(&message).await?;
        }

        Ok(())
    }

    async fn simulate_delivery(&self, message: &GroupMessage) -> Result<(), CoreError> {
        // In real implementation, send via endpoint
        // For now, just log
        Ok(())
    }
}

impl Default for MessageDelivery {
    fn default() -> Self {
        Self::new(DeliveryConfig::default())
    }
}

use std::collections::HashMap;