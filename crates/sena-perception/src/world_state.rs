//! World state management.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::*;
use sena_core::state::AgentLocalState;

/// Global world state shared across agents.
#[derive(Debug)]
pub struct WorldState {
    agent_states: HashMap<AgentId, AgentLocalState>,
    global_entities: HashMap<u32, GlobalEntity>,
    global_blocks: HashMap<BlockKey, GlobalBlock>,
    last_update: chrono::DateTime<chrono::Utc>,
}

/// Global entity tracking.
#[derive(Debug, Clone)]
pub struct GlobalEntity {
    pub entity_id: u32,
    pub entity_type: String,
    pub position: sena_core::event::WorldPosition,
    pub last_seen: chrono::DateTime<chrono::Utc>,
    pub seen_by: Vec<AgentId>,
}

/// Global block tracking.
#[derive(Debug, Clone)]
pub struct GlobalBlock {
    pub position: sena_core::event::WorldPosition,
    pub block_type: String,
    pub block_state: HashMap<String, String>,
    pub last_seen: chrono::DateTime<chrono::Utc>,
    pub seen_by: Vec<AgentId>,
}

/// Block key for hashmap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockKey {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub dimension: u8,
}

impl BlockKey {
    pub fn from_position(pos: &sena_core::event::WorldPosition) -> Self {
        Self {
            x: pos.x as i32,
            y: pos.y as i32,
            z: pos.z as i32,
            dimension: match pos.dimension {
                sena_core::event::Dimension::Overworld => 0,
                sena_core::event::Dimension::Nether => 1,
                sena_core::event::Dimension::End => 2,
                sena_core::event::Dimension::Custom(_) => 3,
            },
        }
    }
}

impl WorldState {
    pub fn new() -> Self {
        Self {
            agent_states: HashMap::new(),
            global_entities: HashMap::new(),
            global_blocks: HashMap::new(),
            last_update: chrono::Utc::now(),
        }
    }

    pub fn update_agent_state(&mut self, agent_id: AgentId, state: AgentLocalState) {
        self.agent_states.insert(agent_id, state);
        self.last_update = chrono::Utc::now();
    }

    pub fn get_agent_state(&self, agent_id: &AgentId) -> Option<&AgentLocalState> {
        self.agent_states.get(agent_id)
    }

    pub fn get_all_agent_states(&self) -> Vec<&AgentLocalState> {
        self.agent_states.values().collect()
    }

    pub fn update_entity(&mut self, entity_id: u32, entity_type: String, position: sena_core::event::WorldPosition, seen_by: AgentId) {
        let entry = self.global_entities.entry(entity_id).or_insert(GlobalEntity {
            entity_id,
            entity_type,
            position,
            last_seen: chrono::Utc::now(),
            seen_by: Vec::new(),
        });
        entry.entity_type = entity_type;
        entry.position = position;
        entry.last_seen = chrono::Utc::now();
        if !entry.seen_by.contains(&seen_by) {
            entry.seen_by.push(seen_by);
        }
    }

    pub fn update_block(&mut self, position: sena_core::event::WorldPosition, block_type: String, block_state: HashMap<String, String>, seen_by: AgentId) {
        let key = BlockKey::from_position(&position);
        let entry = self.global_blocks.entry(key).or_insert(GlobalBlock {
            position,
            block_type,
            block_state,
            last_seen: chrono::Utc::now(),
            seen_by: Vec::new(),
        });
        entry.block_type = block_type;
        entry.block_state = block_state;
        entry.last_seen = chrono::Utc::now();
        if !entry.seen_by.contains(&seen_by) {
            entry.seen_by.push(seen_by);
        }
    }

    pub fn get_entities_in_radius(&self, center: sena_core::event::WorldPosition, radius: f64) -> Vec<&GlobalEntity> {
        self.global_entities.values()
            .filter(|e| e.position.distance_to(&center) <= radius)
            .collect()
    }

    pub fn get_blocks_in_radius(&self, center: sena_core::event::WorldPosition, radius: f64) -> Vec<&GlobalBlock> {
        self.global_blocks.values()
            .filter(|b| b.position.distance_to(&center) <= radius)
            .collect()
    }

    pub fn cleanup_stale(&mut self, max_age: chrono::Duration) {
        let cutoff = chrono::Utc::now() - max_age;
        self.global_entities.retain(|_, e| e.last_seen > cutoff);
        self.global_blocks.retain(|_, b| b.last_seen > cutoff);
    }
}

impl Default for WorldState {
    fn default() -> Self {
        Self::new()
    }
}