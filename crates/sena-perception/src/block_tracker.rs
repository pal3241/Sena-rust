//! Block tracking for perception.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, WorldPosition};
use sena_core::state::BlockSnapshot;
use sena_client::adapter::BlockSnapshot as ClientBlockSnapshot;

/// Block tracker for managing known blocks.
pub struct BlockTracker {
    tracking_radius: f64,
    tracked_blocks: Arc<RwLock<HashMap<AgentId, HashMap<BlockKey, TrackedBlock>>>>,
}

/// Tracked block with metadata.
#[derive(Debug, Clone)]
pub struct TrackedBlock {
    pub position: WorldPosition,
    pub block_type: String,
    pub block_state: HashMap<String, String>,
    pub is_solid: bool,
    pub is_liquid: bool,
    pub hardness: Option<f32>,
    pub first_seen: chrono::DateTime<chrono::Utc>,
    pub last_seen: chrono::DateTime<chrono::Utc>,
    pub seen_by: Vec<AgentId>,
    pub change_count: u32,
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
    pub fn from_position(pos: &WorldPosition) -> Self {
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

impl BlockTracker {
    pub fn new(tracking_radius: f64) -> Self {
        Self {
            tracking_radius,
            tracked_blocks: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Update tracked blocks from perception data.
    pub async fn update(&self, agent_id: AgentId, blocks: &[ClientBlockSnapshot]) {
        let mut tracked = self.tracked_blocks.write();

        let agent_blocks = tracked.entry(agent_id).or_default();

        for block in blocks {
            let key = BlockKey::from_position(&block.position);
            let tracked_block = agent_blocks.entry(key).or_insert(TrackedBlock {
                position: block.position,
                block_type: block.block_type.clone(),
                block_state: block.block_state.clone(),
                is_solid: block.is_solid,
                is_liquid: block.is_liquid,
                hardness: block.hardness,
                first_seen: chrono::Utc::now(),
                last_seen: chrono::Utc::now(),
                seen_by: Vec::new(),
                change_count: 0,
            });

            // Detect changes
            if tracked_block.block_type != block.block_type {
                tracked_block.change_count += 1;
            }

            tracked_block.block_type = block.block_type.clone();
            tracked_block.block_state = block.block_state.clone();
            tracked_block.is_solid = block.is_solid;
            tracked_block.is_liquid = block.is_liquid;
            tracked_block.hardness = block.hardness;
            tracked_block.last_seen = chrono::Utc::now();

            if !tracked_block.seen_by.contains(&agent_id) {
                tracked_block.seen_by.push(agent_id);
            }
        }

        // Clean up stale blocks
        let cutoff = chrono::Utc::now() - chrono::Duration::seconds(60);
        agent_blocks.retain(|_, b| b.last_seen > cutoff);
    }

    /// Get blocks near a position.
    pub async fn get_nearby(&self, agent_id: &AgentId, center: WorldPosition, radius: f64) -> Vec<BlockSnapshot> {
        let tracked = self.tracked_blocks.read();

        if let Some(agent_blocks) = tracked.get(agent_id) {
            agent_blocks.values()
                .filter(|b| b.position.distance_to(&center) <= radius)
                .map(|b| BlockSnapshot {
                    position: b.position,
                    block_type: b.block_type.clone(),
                    block_state: b.block_state.clone(),
                    is_solid: b.is_solid,
                    is_liquid: b.is_liquid,
                    hardness: b.hardness,
                    last_seen: b.last_seen,
                })
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Get all tracked blocks for an agent.
    pub async fn get_all(&self, agent_id: &AgentId) -> Vec<TrackedBlock> {
        self.tracked_blocks.read()
            .get(agent_id)
            .map(|m| m.values().cloned().collect())
            .unwrap_or_default()
    }

    /// Get block by position.
    pub async fn get_block(&self, agent_id: &AgentId, position: WorldPosition) -> Option<TrackedBlock> {
        let key = BlockKey::from_position(&position);
        self.tracked_blocks.read()
            .get(agent_id)
            .and_then(|m| m.get(&key).cloned())
    }

    /// Find blocks of a specific type near a position.
    pub async fn find_blocks(&self, agent_id: &AgentId, center: WorldPosition, radius: f64, block_type: &str) -> Vec<TrackedBlock> {
        let tracked = self.tracked_blocks.read();

        if let Some(agent_blocks) = tracked.get(agent_id) {
            agent_blocks.values()
                .filter(|b| b.position.distance_to(&center) <= radius && b.block_type == block_type)
                .cloned()
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Check if a position has a solid block.
    pub async fn is_solid_at(&self, agent_id: &AgentId, position: WorldPosition) -> bool {
        self.get_block(agent_id, position).await
            .map(|b| b.is_solid)
            .unwrap_or(false)
    }

    /// Check if a position has liquid.
    pub async fn is_liquid_at(&self, agent_id: &AgentId, position: WorldPosition) -> bool {
        self.get_block(agent_id, position).await
            .map(|b| b.is_liquid)
            .unwrap_or(false)
    }
}