//! Minecraft client adapter boundary.
//!
//! Everything above this boundary uses Sena types. Only `sena-client` is
//! allowed to know about Azalea.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::event::{BlockPosition, Dimension, ItemIdentifier, WorldPosition};
use crate::state::InventoryState;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthType {
    #[default]
    Offline,
    Microsoft,
    Mojang,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientConfig {
    pub server_address: String,
    pub username: String,
    pub auth_type: AuthType,
    pub auth_token: Option<String>,
    pub view_distance: i32,
    pub simulation_distance: i32,
    pub connection_timeout_ms: u64,
    pub keepalive_interval_ms: u64,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            server_address: "localhost:25565".to_string(),
            username: "SenaBot".to_string(),
            auth_type: AuthType::Offline,
            auth_token: None,
            view_distance: 10,
            simulation_distance: 5,
            connection_timeout_ms: 30_000,
            keepalive_interval_ms: 20_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Authenticating,
    JoiningWorld,
    Synchronizing,
    Ready,
    Disconnecting,
    RetryWait,
    Failed,
    Disabled,
}

impl ConnectionState {
    pub fn is_ready(self) -> bool {
        matches!(self, Self::Ready)
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Failed | Self::Disabled)
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        use ConnectionState::*;
        matches!(
            (self, next),
            (Disconnected, Connecting | Disabled)
                | (
                    Connecting,
                    Authenticating | JoiningWorld | RetryWait | Failed | Disconnected | Disabled
                )
                | (
                    Authenticating,
                    JoiningWorld | RetryWait | Failed | Disconnected | Disabled
                )
                | (
                    JoiningWorld,
                    Synchronizing | RetryWait | Failed | Disconnected | Disabled
                )
                | (
                    Synchronizing,
                    Ready | RetryWait | Failed | Disconnected | Disabled
                )
                | (Ready, Disconnecting | Failed | Disabled)
                | (Disconnecting, Disconnected | Failed)
                | (RetryWait, Connecting | Failed | Disconnected | Disabled)
                | (Failed, Connecting | Disconnected | Disabled)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionInfo {
    pub server_address: String,
    pub username: String,
    pub connected_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ClientError {
    #[error("client is not connected")]
    NotConnected,

    #[error("connection failed: {0}")]
    ConnectionFailed(String),

    #[error("connection timed out")]
    Timeout,

    #[error("unsupported command: {0}")]
    Unsupported(String),

    #[error("protocol error: {0}")]
    Protocol(String),

    #[error("client internal error: {0}")]
    Internal(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "command")]
pub enum ClientCommand {
    Chat { message: String },
    MoveTo { target: WorldPosition },
    MineBlock { position: BlockPosition },
    AttackEntity { entity_id: u32 },
    InteractEntity { entity_id: u32 },
    UseItem { item: ItemIdentifier },
    DropItem { item: ItemIdentifier, count: u32 },
    Stop,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClientCommandResult {
    pub success: bool,
    pub message: String,
    pub observed: Option<serde_json::Value>,
}

impl ClientCommandResult {
    pub fn success(message: impl Into<String>) -> Self {
        Self {
            success: true,
            message: message.into(),
            observed: None,
        }
    }

    pub fn failure(message: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
            observed: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityObservation {
    pub entity_id: u32,
    pub kind: String,
    pub position: WorldPosition,
    pub health: Option<f32>,
    pub hostile: bool,
    pub player: bool,
    pub distance: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockObservation {
    pub position: BlockPosition,
    pub block_type: String,
    pub solid: bool,
    pub liquid: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldObservation {
    pub sequence: u64,
    pub observed_at: Option<DateTime<Utc>>,
    pub stale: bool,
    pub position: WorldPosition,
    pub rotation: (f32, f32),
    pub health: f32,
    pub max_health: f32,
    pub hunger: f32,
    pub inventory: InventoryState,
    pub entities: Vec<EntityObservation>,
    pub blocks: Vec<BlockObservation>,
}

impl Default for WorldObservation {
    fn default() -> Self {
        Self {
            sequence: 0,
            observed_at: None,
            stale: true,
            position: WorldPosition {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                dimension: Dimension::Overworld,
            },
            rotation: (0.0, 0.0),
            health: 20.0,
            max_health: 20.0,
            hunger: 20.0,
            inventory: InventoryState::default(),
            entities: Vec::new(),
            blocks: Vec::new(),
        }
    }
}

impl WorldObservation {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn mark_stale(&mut self) {
        self.stale = true;
    }
}

#[async_trait::async_trait]
pub trait MinecraftClientAdapter: Send + Sync {
    async fn connect(&self, config: &ClientConfig) -> Result<ConnectionInfo, ClientError>;
    async fn disconnect(&self) -> Result<(), ClientError>;
    async fn observe(&self) -> Result<WorldObservation, ClientError>;
    async fn execute(&self, command: ClientCommand) -> Result<ClientCommandResult, ClientError>;
    fn connection_state(&self) -> ConnectionState;
}
