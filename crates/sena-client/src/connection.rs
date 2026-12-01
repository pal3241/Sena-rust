//! Connection management for Minecraft client.

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use sena_core::error::CoreError;

/// Connection manager for handling Minecraft connection lifecycle.
pub struct ConnectionManager {
    state: Arc<RwLock<ConnectionState>>,
    config: ConnectionConfig,
}

/// Connection state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
    Disconnecting,
    Failed,
}

/// Connection configuration.
#[derive(Debug, Clone)]
pub struct ConnectionConfig {
    pub auto_reconnect: bool,
    pub max_reconnect_attempts: u32,
    pub reconnect_delay: Duration,
    pub connection_timeout: Duration,
    pub keepalive_interval: Duration,
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        Self {
            auto_reconnect: true,
            max_reconnect_attempts: 10,
            reconnect_delay: Duration::from_secs(5),
            connection_timeout: Duration::from_secs(30),
            keepalive_interval: Duration::from_secs(20),
        }
    }
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(RwLock::new(ConnectionState::Disconnected)),
            config: ConnectionConfig::default(),
        }
    }

    pub fn with_config(mut self, config: ConnectionConfig) -> Self {
        self.config = config;
        self
    }

    pub async fn state(&self) -> ConnectionState {
        *self.state.read().await
    }

    pub async fn set_state(&self, state: ConnectionState) {
        *self.state.write().await = state;
    }

    pub async fn is_connected(&self) -> bool {
        matches!(*self.state.read().await, ConnectionState::Connected)
    }

    pub async fn attempt_reconnect(&self) -> Result<(), CoreError> {
        let mut attempts = 0;
        while attempts < self.config.max_reconnect_attempts {
            *self.state.write().await = ConnectionState::Reconnecting;

            // In real implementation, this would attempt actual reconnection
            tokio::time::sleep(self.config.reconnect_delay).await;

            attempts += 1;
        }

        *self.state.write().await = ConnectionState::Failed;
        Err(CoreError::MinecraftConnectionError("Max reconnect attempts reached".to_string()))
    }
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}