//! Entity tracking for perception.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, WorldPosition};
use sena_core::state::EntitySnapshot;
use sena_client::adapter::EntitySnapshot as ClientEntitySnapshot;

/// Entity tracker for managing known entities.
pub struct EntityTracker {
    tracking_radius: f64,
    tracked_entities: Arc<RwLock<HashMap<AgentId, HashMap<u32, TrackedEntity>>>>,
}

/// Tracked entity with metadata.
#[derive(Debug, Clone)]
pub struct TrackedEntity {
    pub entity_id: u32,
    pub entity_type: String,
    pub position: WorldPosition,
    pub rotation: (f32, f32),
    pub health: Option<f32>,
    pub max_health: Option<f32>,
    pub is_hostile: bool,
    pub is_player: bool,
    pub is_passive: bool,
    pub first_seen: chrono::DateTime<chrono::Utc>,
    pub last_seen: chrono::DateTime<chrono::Utc>,
    pub seen_by: Vec<AgentId>,
    pub movement_history: Vec<WorldPosition>,
}

impl EntityTracker {
    pub fn new(tracking_radius: f64) -> Self {
        Self {
            tracking_radius,
            tracked_entities: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Update tracked entities from perception data.
    pub async fn update(&self, agent_id: AgentId, entities: &[ClientEntitySnapshot]) {
        let mut tracked = self.tracked_entities.write();

        let agent_entities = tracked.entry(agent_id).or_default();

        for entity in entities {
            let tracked_entity = agent_entities.entry(entity.entity_id).or_insert(TrackedEntity {
                entity_id: entity.entity_id,
                entity_type: entity.entity_type.clone(),
                position: entity.position,
                rotation: entity.rotation,
                health: entity.health,
                max_health: entity.max_health,
                is_hostile: entity.is_hostile,
                is_player: entity.is_player,
                is_passive: entity.is_passive,
                first_seen: chrono::Utc::now(),
                last_seen: chrono::Utc::now(),
                seen_by: Vec::new(),
                movement_history: Vec::new(),
            });

            // Update position history
            tracked_entity.movement_history.push(entity.position);
            if tracked_entity.movement_history.len() > 10 {
                tracked_entity.movement_history.remove(0);
            }

            tracked_entity.position = entity.position;
            tracked_entity.rotation = entity.rotation;
            tracked_entity.health = entity.health;
            tracked_entity.max_health = entity.max_health;
            tracked_entity.last_seen = chrono::Utc::now();

            if !tracked_entity.seen_by.contains(&agent_id) {
                tracked_entity.seen_by.push(agent_id);
            }
        }

        // Clean up stale entities
        let cutoff = chrono::Utc::now() - chrono::Duration::seconds(30);
        agent_entities.retain(|_, e| e.last_seen > cutoff);
    }

    /// Get entities near a position.
    pub async fn get_nearby(&self, agent_id: &AgentId, center: WorldPosition, radius: f64) -> Vec<EntitySnapshot> {
        let tracked = self.tracked_entities.read();

        if let Some(agent_entities) = tracked.get(agent_id) {
            agent_entities.values()
                .filter(|e| e.position.distance_to(&center) <= radius)
                .map(|e| EntitySnapshot {
                    entity_id: e.entity_id,
                    entity_type: e.entity_type.clone(),
                    position: e.position,
                    rotation: e.rotation,
                    health: e.health,
                    max_health: e.max_health,
                    is_hostile: e.is_hostile,
                    is_player: e.is_player,
                    is_passive: e.is_passive,
                    distance: e.position.distance_to(&center),
                    last_seen: e.last_seen,
                    metadata: std::collections::HashMap::new(),
                })
                .collect()
        } else {
            Vec::new()
        }
    }

    /// Get all tracked entities for an agent.
    pub async fn get_all(&self, agent_id: &AgentId) -> Vec<TrackedEntity> {
        self.tracked_entities.read()
            .get(agent_id)
            .map(|m| m.values().cloned().collect())
            .unwrap_or_default()
    }

    /// Get entity by ID.
    pub async fn get_entity(&self, agent_id: &AgentId, entity_id: u32) -> Option<TrackedEntity> {
        self.tracked_entities.read()
            .get(agent_id)
            .and_then(|m| m.get(&entity_id).cloned())
    }

    /// Predict entity position based on movement history.
    pub async fn predict_position(&self, agent_id: &AgentId, entity_id: u32, ahead_ticks: u32) -> Option<WorldPosition> {
        let tracked = self.tracked_entities.read();
        let agent_entities = tracked.get(agent_id)?;
        let entity = agent_entities.get(&entity_id)?;

        if entity.movement_history.len() < 2 {
            return Some(entity.position);
        }

        // Simple linear prediction
        let last = entity.movement_history.last()?;
        let prev = entity.movement_history.get(entity.movement_history.len() - 2)?;

        let dx = (last.x - prev.x) * ahead_ticks as f64;
        let dy = (last.y - prev.y) * ahead_ticks as f64;
        let dz = (last.z - prev.z) * ahead_ticks as f64;

        Some(WorldPosition::new(
            last.x + dx,
            last.y + dy,
            last.z + dz,
            last.dimension,
        ))
    }
}