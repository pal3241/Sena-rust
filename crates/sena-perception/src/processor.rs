//! Perception processor - converts raw client data into structured world state.

use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::*;
use sena_core::event::{WorldPosition, ItemIdentifier};
use sena_core::state::{AgentLocalState, InventoryState, EntitySnapshot, BlockSnapshot, PlayerSnapshot, GameMode, TrustLevel};
use sena_core::error::CoreError;
use sena_client::adapter::PerceptionData;
use crate::world_state::WorldState;
use crate::entity_tracker::EntityTracker;
use crate::block_tracker::BlockTracker;
use crate::threat_detector::ThreatDetector;

/// Perception processor.
pub struct PerceptionProcessor {
    world_state: Arc<RwLock<WorldState>>,
    entity_tracker: EntityTracker,
    block_tracker: BlockTracker,
    threat_detector: ThreatDetector,
    config: PerceptionConfig,
}

/// Perception configuration.
#[derive(Debug, Clone)]
pub struct PerceptionConfig {
    pub entity_tracking_radius: f64,
    pub block_tracking_radius: f64,
    pub player_tracking_radius: f64,
    pub threat_detection_enabled: bool,
    pub state_freshness_threshold_ms: u64,
}

impl Default for PerceptionConfig {
    fn default() -> Self {
        Self {
            entity_tracking_radius: 64.0,
            block_tracking_radius: 32.0,
            player_tracking_radius: 100.0,
            threat_detection_enabled: true,
            state_freshness_threshold_ms: 5000,
        }
    }
}

impl PerceptionProcessor {
    pub fn new(config: PerceptionConfig) -> Self {
        Self {
            world_state: Arc::new(RwLock::new(WorldState::new())),
            entity_tracker: EntityTracker::new(config.entity_tracking_radius),
            block_tracker: BlockTracker::new(config.block_tracking_radius),
            threat_detector: ThreatDetector::new(),
            config,
        }
    }

    /// Process raw perception data from client.
    pub async fn process(&self, agent_id: AgentId, data: PerceptionData) -> Result<AgentLocalState, CoreError> {
        // Update trackers
        self.entity_tracker.update(agent_id, &data.nearby_entities).await;
        self.block_tracker.update(agent_id, &data.nearby_blocks).await;

        // Detect threats
        let threats = if self.config.threat_detection_enabled {
            self.threat_detector.detect(agent_id, &data).await?
        } else {
            Vec::new()
        };

        // Build local state
        let mut state = AgentLocalState::new(agent_id, Default::default(), Default::default());
        state.position = data.position;
        state.rotation = data.rotation;
        state.health = data.health;
        state.hunger = data.hunger;
        state.inventory = data.inventory;
        state.nearby_entities = self.entity_tracker.get_nearby(agent_id, data.position, self.config.entity_tracking_radius).await;
        state.nearby_blocks = self.block_tracker.get_nearby(agent_id, data.position, self.config.block_tracking_radius).await;
        state.threat_level = self.threat_detector.assess_threat_level(&threats);
        state.active_threats = threats;
        state.last_update = chrono::Utc::now();

        // Update world state
        self.world_state.write().update_agent_state(agent_id, state.clone());

        Ok(state)
    }

    /// Get the world state.
    pub fn world_state(&self) -> Arc<RwLock<WorldState>> {
        self.world_state.clone()
    }

    /// Get entity tracker.
    pub fn entity_tracker(&self) -> &EntityTracker {
        &self.entity_tracker
    }

    /// Get block tracker.
    pub fn block_tracker(&self) -> &BlockTracker {
        &self.block_tracker
    }

    /// Get threat detector.
    pub fn threat_detector(&self) -> &ThreatDetector {
        &self.threat_detector
    }
}