//! Perception system for Minecraft client.

use std::sync::Arc;
use azalea::Client;
use azalea::ecs::{Entity, Query, With};
use azalea::world::{BlockPos, ChunkPos};
use azalea::inventory::Inventory;
use azalea::entity::Position;
use azalea::entity::metadata::Health;
use azalea::entity::metadata::Food;
use sena_core::identity::*;
use sena_core::event::{WorldPosition, ItemIdentifier};
use sena_core::state::{InventoryState, InventorySlot, EquipmentState};
use sena_core::error::CoreError;

/// Client perception system.
pub struct ClientPerception {
    cached_state: ClientPerceptionState,
}

/// Cached perception state.
#[derive(Debug, Clone, Default)]
pub struct ClientPerceptionState {
    pub position: WorldPosition,
    pub rotation: (f32, f32),
    pub health: f32,
    pub max_health: f32,
    pub hunger: f32,
    pub max_hunger: f32,
    pub inventory: InventoryState,
    pub equipment: EquipmentState,
    pub nearby_entities: Vec<EntitySnapshot>,
    pub nearby_blocks: Vec<BlockSnapshot>,
    pub nearby_players: Vec<PlayerSnapshot>,
    pub last_update: chrono::DateTime<chrono::Utc>,
}

/// Entity snapshot.
#[derive(Debug, Clone)]
pub struct EntitySnapshot {
    pub entity_id: u32,
    pub entity_type: String,
    pub position: WorldPosition,
    pub rotation: (f32, f32),
    pub health: Option<f32>,
    pub max_health: Option<f32>,
    pub is_hostile: bool,
    pub is_player: bool,
    pub is_passive: bool,
    pub distance: f64,
}

/// Block snapshot.
#[derive(Debug, Clone)]
pub struct BlockSnapshot {
    pub position: WorldPosition,
    pub block_type: String,
    pub block_state: std::collections::HashMap<String, String>,
    pub is_solid: bool,
    pub is_liquid: bool,
    pub hardness: Option<f32>,
}

/// Player snapshot.
#[derive(Debug, Clone)]
pub struct PlayerSnapshot {
    pub entity_id: u32,
    pub username: String,
    pub position: WorldPosition,
    pub rotation: (f32, f32),
    pub health: f32,
    pub gamemode: GameMode,
    pub is_sneaking: bool,
    pub is_sprinting: bool,
    pub held_item: Option<ItemIdentifier>,
    pub distance: f64,
}

/// Game mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    Survival,
    Creative,
    Adventure,
    Spectator,
}

impl ClientPerception {
    pub fn new() -> Self {
        Self {
            cached_state: ClientPerceptionState::default(),
        }
    }

    /// Update perception from the client.
    pub async fn update(&mut self, client: &Client) -> Result<(), CoreError> {
        // In a real implementation, this would query the Azalea ECS for:
        // - Player position, rotation, health, hunger
        // - Inventory contents
        // - Nearby entities
        // - Nearby blocks
        // - Nearby players

        self.cached_state.last_update = chrono::Utc::now();

        // Mock implementation for now
        self.cached_state.position = WorldPosition::default();
        self.cached_state.health = 20.0;
        self.cached_state.max_health = 20.0;
        self.cached_state.hunger = 20.0;
        self.cached_state.max_hunger = 20.0;

        Ok(())
    }

    /// Get the current perception state.
    pub fn state(&self) -> &ClientPerceptionState {
        &self.cached_state
    }

    /// Get mutable state.
    pub fn state_mut(&mut self) -> &mut ClientPerceptionState {
        &mut self.cached_state
    }

    /// Convert to Sena perception data.
    pub fn to_perception_data(&self) -> crate::adapter::PerceptionData {
        crate::adapter::PerceptionData {
            position: self.cached_state.position,
            rotation: self.cached_state.rotation,
            health: self.cached_state.health,
            hunger: self.cached_state.hunger,
            inventory: self.cached_state.inventory.clone(),
            nearby_entities: self.cached_state.nearby_entities.iter().map(|e| crate::adapter::EntitySnapshot {
                entity_id: e.entity_id,
                entity_type: e.entity_type.clone(),
                position: e.position,
                health: e.health,
                is_hostile: e.is_hostile,
            }).collect(),
            nearby_blocks: self.cached_state.nearby_blocks.iter().map(|b| crate::adapter::BlockSnapshot {
                position: b.position,
                block_type: b.block_type.clone(),
                is_solid: b.is_solid,
            }).collect(),
        }
    }
}

impl Default for ClientPerception {
    fn default() -> Self {
        Self::new()
    }
}