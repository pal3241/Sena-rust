//! Threat detector for identifying threats from perception.

use sena_core::identity::{AgentId, WorldPosition};
use sena_core::state::{AgentLocalState, ThreatLevel, ThreatInfo};
use sena_core::error::CoreError;
use crate::profiles::{MobThreatProfile, ThreatProfileRegistry};

/// Threat detector for identifying threats from perception data.
pub struct ThreatDetector {
    profiles: ThreatProfileRegistry,
}

impl ThreatDetector {
    pub fn new() -> Self {
        Self {
            profiles: ThreatProfileRegistry::new(),
        }
    }

    /// Detect threats from agent state.
    pub async fn detect(&self, agent_state: &AgentLocalState) -> Result<Vec<ThreatInfo>, CoreError> {
        let mut threats = Vec::new();

        for entity in &agent_state.nearby_entities {
            if entity.is_hostile {
                if let Some(profile) = self.profiles.get_profile(&entity.entity_type) {
                    let distance = agent_state.position.distance_to(&entity.position);
                    let threat_level = self.calculate_threat_level(profile, distance, entity.health);

                    threats.push(ThreatInfo {
                        threat_id: format!("{}-{}", entity.entity_type, entity.entity_id),
                        entity_type: entity.entity_type.clone(),
                        position: entity.position,
                        distance,
                        threat_level,
                        attack_range: profile.attack_range,
                        movement_speed: profile.movement_speed,
                        last_seen: chrono::Utc::now(),
                        is_targeting_agent: false, // Would need entity AI state
                    });
                }
            }
        }

        Ok(threats)
    }

    fn calculate_threat_level(
        &self,
        profile: &MobThreatProfile,
        distance: f64,
        health: Option<f32>,
    ) -> ThreatLevel {
        let mut threat = profile.base_threat as u8;

        // Increase threat if in attack range
        if distance <= profile.attack_range {
            threat = threat.saturating_add(1);
        }

        // Increase threat if very close
        if distance <= 5.0 {
            threat = threat.saturating_add(1);
        }

        // Increase threat if mob is at full health
        if let Some(h) = health {
            if h > 15.0 {
                threat = threat.saturating_add(1);
            }
        }

        match threat {
            0 => ThreatLevel::None,
            1 => ThreatLevel::Low,
            2 => ThreatLevel::Moderate,
            3 => ThreatLevel::High,
            _ => ThreatLevel::Critical,
        }
    }
}

impl Default for ThreatDetector {
    fn default() -> Self {
        Self::new()
    }
}