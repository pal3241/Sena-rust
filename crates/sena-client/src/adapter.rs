//! Minecraft client adapter - abstraction layer over Azalea.

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use azalea::Client;
use azalea::prelude::*;
use azalea::ecs::Entity;
use azalea::world::{BlockPos, ChunkPos};
use azalea::inventory::Inventory;
use azalea::pathfinder::Pathfinder;
use azalea::protocol::packets::game::ServerboundPlayerAction;
use sena_core::identity::*;
use sena_core::event::{WorldPosition, ItemIdentifier};
use sena_core::state::{InventoryState, InventorySlot, EquipmentState};
use sena_core::error::CoreError;
use sena_observability::ComponentLogger;
use crate::connection::ConnectionManager;
use crate::perception::ClientPerception;
use crate::action_executor::ClientActionExecutor;

/// Minecraft client adapter for Sena.
pub struct MinecraftClientAdapter {
    client: Option<Client>,
    connection: ConnectionManager,
    perception: ClientPerception,
    action_executor: ClientActionExecutor,
    config: ClientConfig,
    logger: ComponentLogger,
    connected: Arc<RwLock<bool>>,
}

/// Client configuration.
#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub server_address: String,
    pub username: String,
    pub auth_type: AuthType,
    pub auth_token: Option<String>,
    pub view_distance: i32,
    pub simulation_distance: i32,
    pub enable_compression: bool,
    pub connection_timeout: Duration,
    pub keepalive_interval: Duration,
}

/// Authentication type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthType {
    Offline,
    Microsoft,
    Mojang,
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
            enable_compression: true,
            connection_timeout: Duration::from_secs(30),
            keepalive_interval: Duration::from_secs(20),
        }
    }
}

impl MinecraftClientAdapter {
    /// Create a new client adapter.
    pub fn new(config: ClientConfig) -> Self {
        Self {
            client: None,
            connection: ConnectionManager::new(),
            perception: ClientPerception::new(),
            action_executor: ClientActionExecutor::new(),
            config,
            logger: ComponentLogger::new("minecraft-client"),
            connected: Arc::new(RwLock::new(false)),
        }
    }

    /// Connect to the Minecraft server.
    pub async fn connect(&mut self) -> Result<(), CoreError> {
        self.logger.info("Connecting to Minecraft server", &[
            ("address", &self.config.server_address),
            ("username", &self.config.username),
        ]);

        let account = self.create_account().await?;
        let client = Client::new(account).await;

        // Set up event handlers
        self.setup_event_handlers(&client).await;

        // Start the client
        let _handle = client.start().await?;

        self.client = Some(client);
        *self.connected.write().await = true;

        self.logger.info("Connected to Minecraft server", &[]);
        Ok(())
    }

    /// Disconnect from the server.
    pub async fn disconnect(&mut self) -> Result<(), CoreError> {
        self.logger.info("Disconnecting from Minecraft server", &[]);

        if let Some(client) = &self.client {
            client.shutdown().await?;
        }

        self.client = None;
        *self.connected.write().await = false;

        self.logger.info("Disconnected from Minecraft server", &[]);
        Ok(())
    }

    /// Check if connected.
    pub async fn is_connected(&self) -> bool {
        *self.connected.read().await
    }

    /// Get the perception system.
    pub fn perception(&self) -> &ClientPerception {
        &self.perception
    }

    /// Get the action executor.
    pub fn action_executor(&self) -> &ClientActionExecutor {
        &self.action_executor
    }

    /// Get the underlying Azalea client (for advanced use).
    pub fn azalea_client(&self) -> Option<&Client> {
        self.client.as_ref()
    }

    /// Create account based on auth type.
    async fn create_account(&self) -> Result<azalea::Account, CoreError> {
        match self.config.auth_type {
            AuthType::Offline => {
                Ok(azalea::Account::offline(&self.config.username))
            }
            AuthType::Microsoft => {
                if let Some(token) = &self.config.auth_token {
                    Ok(azalea::Account::microsoft(token.clone()))
                } else {
                    Err(CoreError::ConfigurationError("Microsoft auth token required".to_string()))
                }
            }
            AuthType::Mojang => {
                if let Some(token) = &self.config.auth_token {
                    Ok(azalea::Account::mojang(token.clone()))
                } else {
                    Err(CoreError::ConfigurationError("Mojang auth token required".to_string()))
                }
            }
        }
    }

    /// Set up event handlers for the client.
    async fn setup_event_handlers(&mut self, client: &Client) {
        // In a real implementation, this would set up Bevy ECS event handlers
        // for entity updates, block changes, inventory changes, etc.
    }

    /// Update perception data.
    pub async fn update_perception(&mut self) -> Result<(), CoreError> {
        if let Some(client) = &self.client {
            self.perception.update(client).await?;
        }
        Ok(())
    }
}

/// Client state snapshot.
#[derive(Debug, Clone)]
pub struct ClientStateSnapshot {
    pub position: WorldPosition,
    pub rotation: (f32, f32),
    pub health: f32,
    pub max_health: f32,
    pub hunger: f32,
    pub max_hunger: f32,
    pub inventory: InventoryState,
    pub equipment: EquipmentState,
    pub gamemode: GameMode,
    pub on_ground: bool,
    pub velocity: (f64, f64, f64),
}

/// Game mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    Survival,
    Creative,
    Adventure,
    Spectator,
}