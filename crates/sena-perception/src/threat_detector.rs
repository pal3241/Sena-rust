//! Threat detection for perception.

use std::collections::HashMap;
use sena_core::identity::{AgentId, WorldPosition};
use sena_core::state::{EntitySnapshot, ThreatLevel, ThreatInfo};
use sena_client::adapter::EntitySnapshot as ClientEntitySnapshot;
use sena_core::error::CoreError;

/// Threat detector for identifying dangers.
pub struct ThreatDetector {
    hostile_mobs: HashMap<String, MobThreatProfile>,
    threat_history: HashMap<AgentId, Vec<ThreatEvent>>,
}

/// Mob threat profile.
#[derive(Debug, Clone)]
pub struct MobThreatProfile {
    pub base_threat: ThreatLevel,
    pub attack_range: f64,
    pub movement_speed: f64,
    pub attack_damage: f32,
    pub special_abilities: Vec<String>,
}

/// Threat event for history.
#[derive(Debug, Clone)]
pub struct ThreatEvent {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub threat: ThreatInfo,
    pub agent_position: WorldPosition,
}

impl ThreatDetector {
    pub fn new() -> Self {
        let mut hostile_mobs = HashMap::new();

        // Register known hostile mobs with threat profiles
        hostile_mobs.insert("zombie".to_string(), MobThreatProfile {
            base_threat: ThreatLevel::Moderate,
            attack_range: 2.0,
            movement_speed: 2.3,
            attack_damage: 3.0,
            special_abilities: vec![],
        });

        hostile_mobs.insert("skeleton".to_string(), MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 16.0,
            movement_speed: 2.5,
            attack_damage: 4.0,
            special_abilities: vec!["ranged".to_string()],
        });

        hostile_mobs.insert("creeper".to_string(), MobThreatProfile {
            base_threat: ThreatLevel::Critical,
            attack_range: 3.0,
            movement_speed: 2.0,
            attack_damage: 49.0,
            special_abilities: vec!["explode".to_string()],
        });

        hostile_mobs.insert("spider".to_string(), MobThreatProfile {
            base_threat: ThreatLevel::Moderate,
            attack_range: 2.0,
            movement_speed: 2.6,
            attack_damage: 3.0,
            special_abilities: vec!["climb".to_string()],
        });

        hostile_mobs.insert("enderman".to_string(), MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 3.0,
            movement_speed: 2.5,
            attack_damage: 7.0,
            special_abilities: vec!["teleport".to_string(), "aggro_on_look".to_string()],
        });

        hostile_mobs.insert("witch".to_string(), MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 10.0,
            movement_speed: 2.5,
            attack_damage: 6.0,
            special_abilities: vec!["ranged".to_string(), "potions".to_string()],
        });

        hostile_mobs.insert("blaze".to_string(), MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 16.0,
            movement_speed: 2.3,
            attack_damage: 6.0,
            special_abilities: vec!["ranged".to_string(), "fire".to_string(), "fly".to_string()],
        });

        hostile_mobs.insert("ghast".to_string(), MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 64.0,
            movement_speed: 1.5,
            attack_damage: 15.0,
            special_abilities: vec!["ranged".to_string(), "fly".to_string(), "explosive".to_string()],
        });

        hostile_mobs.insert("warden".to_string(), MobThreatProfile {
            base_threat: ThreatLevel::Critical,
            attack_range: 20.0,
            movement_speed: 3.0,
            attack_damage: 30.0,
            special_abilities: vec!["sonic_boom".to_string(), "darkness".to_string(), "smell".to_string()],
        });

        Self {
            hostile_mobs,
            threat_history: HashMap::new(),
        }
    }

    /// Detect threats from perception data.
    pub async fn detect(&mut self, agent_id: AgentId, data: &crate::adapter::PerceptionData) -> Result<Vec<ThreatInfo>, CoreError> {
        let mut threats = Vec::new();

        for entity in &data.nearby_entities {
            if entity.is_hostile {
                if let Some(profile) = self.hostile_mobs.get(&entity.entity_type) {
                    let distance = data.position.distance_to(&entity.position);
                    let threat_level = self.calculate_threat_level(profile, distance, entity.health);

                    let threat = ThreatInfo {
                        threat_id: format!("{}-{}", entity.entity_type, entity.entity_id),
                        entity_type: entity.entity_type.clone(),
                        position: entity.position,
                        distance,
                        threat_level,
                        attack_range: profile.attack_range,
                        movement_speed: profile.movement_speed,
                        last_seen: chrono::Utc::now(),
                        is_targeting_agent: self.is_targeting_agent(agent_id, entity.entity_id).await,
                    };

                    threats.push(threat);
                }
            }
        }

        // Sort by threat level and distance
        threats.sort_by(|a, b| {
            b.threat_level.cmp(&a.threat_level)
                .then_with(|| a.distance.partial_cmp(&b.distance).unwrap())
        });

        // Record in history
        for threat in &threats {
            self.threat_history
                .entry(agent_id)
                .or_default()
                .push(ThreatEvent {
                    timestamp: chrono::Utc::now(),
                    threat: threat.clone(),
                    agent_position: data.position,
                });
        }

        // Keep only recent history
        if let Some(history) = self.threat_history.get_mut(&agent_id) {
            let cutoff = chrono::Utc::now() - chrono::Duration::minutes(5);
            history.retain(|e| e.timestamp > cutoff);
        }

        Ok(threats)
    }

    /// Calculate threat level based on profile and context.
    fn calculate_threat_level(&self, profile: &MobThreatProfile, distance: f64, health: Option<f32>) -> ThreatLevel {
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

        ThreatLevel::from_u8(threat.min(ThreatLevel::Critical as u8)).unwrap_or(ThreatLevel::Critical)
    }

    /// Check if entity is targeting the agent.
    async fn is_targeting_agent(&self, agent_id: AgentId, entity_id: u32) -> bool {
        // In real implementation, check entity AI target
        // For now, return true if hostile and close
        false
    }

    /// Assess overall threat level from multiple threats.
    pub fn assess_threat_level(&self, threats: &[ThreatInfo]) -> ThreatLevel {
        if threats.is_empty() {
            return ThreatLevel::None;
        }

        // Return highest threat level
        threats.iter()
            .map(|t| t.threat_level)
            .max()
            .unwrap_or(ThreatLevel::None)
    }

    /// Get threat history for an agent.
    pub fn get_history(&self, agent_id: &AgentId) -> Vec<&ThreatEvent> {
        self.threat_history.get(agent_id)
            .map(|h| h.iter().collect())
            .unwrap_or_default()
    }

    /// Get known mob threat profile.
    pub fn get_mob_profile(&self, mob_type: &str) -> Option<&MobThreatProfile> {
        self.hostile_mobs.get(mob_type)
    }
}

impl Default for ThreatDetector {
    fn default() -> Self {
        Self::new()
    }
}

/// Extension for ThreatLevel to create from u8.
impl ThreatLevel {
    fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(ThreatLevel::None),
            1 => Some(ThreatLevel::Low),
            2 => Some(ThreatLevel::Moderate),
            3 => Some(ThreatLevel::High),
            4 => Some(ThreatLevel::Critical),
            _ => None,
        }
    }
}