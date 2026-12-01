//! Threat assessor for evaluating danger levels.

use std::collections::HashMap;
use sena_core::identity::{AgentId, WorldPosition};
use sena_core::state::{AgentLocalState, ThreatLevel, ThreatInfo};
use sena_core::error::CoreError;
use sena_perception::ThreatDetector;
use crate::profiles::{MobThreatProfile, ThreatProfileRegistry};

/// Threat assessor for evaluating overall threat level.
pub struct ThreatAssessor {
    detector: ThreatDetector,
    profiles: ThreatProfileRegistry,
    config: ThreatAssessorConfig,
}

/// Threat assessor configuration.
#[derive(Debug, Clone)]
pub struct ThreatAssessorConfig {
    pub threat_thresholds: ThreatThresholds,
    pub group_threat_multiplier: f32,
    pub health_threat_weight: f32,
    pub hunger_threat_weight: f32,
}

impl Default for ThreatAssessorConfig {
    fn default() -> Self {
        Self {
            threat_thresholds: ThreatThresholds::default(),
            group_threat_multiplier: 0.8,
            health_threat_weight: 1.5,
            hunger_threat_weight: 1.0,
        }
    }
}

/// Threat level thresholds.
#[derive(Debug, Clone)]
pub struct ThreatThresholds {
    pub safe_max: u32,
    pub low_max: u32,
    pub moderate_max: u32,
    pub high_max: u32,
}

impl Default for ThreatThresholds {
    fn default() -> Self {
        Self {
            safe_max: 0,
            low_max: 1,
            moderate_max: 3,
            high_max: 5,
        }
    }
}

/// Threat assessment result.
#[derive(Debug, Clone)]
pub struct ThreatAssessment {
    pub overall_level: ThreatLevel,
    pub threat_score: f32,
    pub threats: Vec<ThreatInfo>,
    pub recommendation: ThreatRecommendation,
    pub factors: Vec<ThreatFactor>,
}

/// Threat recommendation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreatRecommendation {
    Continue,
    Monitor,
    Reposition,
    Retreat,
    Emergency,
}

/// Threat factor contributing to assessment.
#[derive(Debug, Clone)]
pub struct ThreatFactor {
    pub name: String,
    pub level: ThreatLevel,
    pub description: String,
    pub weight: f32,
}

impl ThreatAssessor {
    pub fn new(config: ThreatAssessorConfig) -> Self {
        Self {
            detector: ThreatDetector::new(),
            profiles: ThreatProfileRegistry::new(),
            config,
        }
    }

    /// Assess threat level for agent.
    pub async fn assess(&mut self, agent_state: &AgentLocalState) -> Result<ThreatAssessment, CoreError> {
        // Detect threats from perception
        let threats = self.detector.detect(agent_state).await?;

        // Calculate threat score
        let threat_score = self.calculate_threat_score(agent_state, &threats);

        // Determine overall level
        let overall_level = self.determine_level(threat_score);

        // Generate recommendation
        let recommendation = self.generate_recommendation(overall_level, agent_state, &threats);

        // Identify factors
        let factors = self.identify_factors(agent_state, &threats, threat_score);

        Ok(ThreatAssessment {
            overall_level,
            threat_score,
            threats,
            recommendation,
            factors,
        })
    }

    fn calculate_threat_score(&self, state: &AgentLocalState, threats: &[ThreatInfo]) -> f32 {
        let mut score = 0.0;

        // Base threat from detected entities
        for threat in threats {
            score += self.threat_info_score(threat);
        }

        // Health factor
        let health_ratio = state.health / state.max_health;
        if health_ratio < 0.3 {
            score += 3.0 * self.config.health_threat_weight;
        } else if health_ratio < 0.5 {
            score += 1.5 * self.config.health_threat_weight;
        }

        // Hunger factor
        let hunger_ratio = state.hunger / state.max_hunger;
        if hunger_ratio < 0.3 {
            score += 2.0 * self.config.hunger_threat_weight;
        } else if hunger_ratio < 0.5 {
            score += 1.0 * self.config.hunger_threat_weight;
        }

        // Equipment durability
        if let Some(durability) = state.equipment.armor_durability_avg() {
            if durability < 0.2 {
                score += 2.0;
            } else if durability < 0.5 {
                score += 1.0;
            }
        }

        // Group support
        if !state.group_memberships.is_empty() {
            score *= self.config.group_threat_multiplier;
        }

        score
    }

    fn threat_info_score(&self, threat: &ThreatInfo) -> f32 {
        let base = match threat.threat_level {
            ThreatLevel::Critical => 5.0,
            ThreatLevel::High => 3.0,
            ThreatLevel::Moderate => 1.5,
            ThreatLevel::Low => 0.5,
            ThreatLevel::None => 0.0,
        };

        // Distance modifier
        let distance_factor = if threat.distance < 5.0 {
            2.0
        } else if threat.distance < 10.0 {
            1.5
        } else if threat.distance < 20.0 {
            1.0
        } else {
            0.5
        };

        // Attack range modifier
        let range_factor = if threat.distance <= threat.attack_range {
            1.5
        } else {
            1.0
        };

        base * distance_factor * range_factor
    }

    fn determine_level(&self, score: f32) -> ThreatLevel {
        let thresholds = &self.config.threat_thresholds;
        if score <= thresholds.safe_max as f32 {
            ThreatLevel::Safe
        } else if score <= thresholds.low_max as f32 {
            ThreatLevel::Low
        } else if score <= thresholds.moderate_max as f32 {
            ThreatLevel::Moderate
        } else if score <= thresholds.high_max as f32 {
            ThreatLevel::High
        } else {
            ThreatLevel::Critical
        }
    }

    fn generate_recommendation(
        &self,
        level: ThreatLevel,
        state: &AgentLocalState,
        threats: &[ThreatInfo],
    ) -> ThreatRecommendation {
        match level {
            ThreatLevel::Safe => ThreatRecommendation::Continue,
            ThreatLevel::Low => ThreatRecommendation::Monitor,
            ThreatLevel::Moderate => {
                if state.health_ratio() < 0.5 || state.hunger_ratio() < 0.5 {
                    ThreatRecommendation::Retreat
                } else {
                    ThreatRecommendation::Reposition
                }
            }
            ThreatLevel::High => ThreatRecommendation::Retreat,
            ThreatLevel::Critical => ThreatRecommendation::Emergency,
        }
    }

    fn identify_factors(
        &self,
        state: &AgentLocalState,
        threats: &[ThreatInfo],
        score: f32,
    ) -> Vec<ThreatFactor> {
        let mut factors = Vec::new();

        // Entity threats
        if !threats.is_empty() {
            let max_threat = threats.iter()
                .max_by_key(|t| t.threat_level as u8)
                .unwrap();
            factors.push(ThreatFactor {
                name: "entities".to_string(),
                level: max_threat.threat_level,
                description: format!("{} hostile entities nearby", threats.len()),
                weight: 1.0,
            });
        }

        // Health
        if state.is_critical_health() {
            factors.push(ThreatFactor {
                name: "health".to_string(),
                level: ThreatLevel::Critical,
                description: format!("Health critical: {:.0}%", state.health_ratio() * 100.0),
                weight: self.config.health_threat_weight,
            });
        } else if state.health_ratio() < 0.5 {
            factors.push(ThreatFactor {
                name: "health".to_string(),
                level: ThreatLevel::Moderate,
                description: format!("Health low: {:.0}%", state.health_ratio() * 100.0),
                weight: self.config.health_threat_weight,
            });
        }

        // Hunger
        if state.is_low_hunger() {
            factors.push(ThreatFactor {
                name: "hunger".to_string(),
                level: ThreatLevel::High,
                description: format!("Hunger critical: {:.0}%", state.hunger_ratio() * 100.0),
                weight: self.config.hunger_threat_weight,
            });
        } else if state.hunger_ratio() < 0.5 {
            factors.push(ThreatFactor {
                name: "hunger".to_string(),
                level: ThreatLevel::Moderate,
                description: format!("Hunger low: {:.0}%", state.hunger_ratio() * 100.0),
                weight: self.config.hunger_threat_weight,
            });
        }

        // Equipment
        if let Some(durability) = state.equipment.armor_durability_avg() {
            if durability < 0.2 {
                factors.push(ThreatFactor {
                    name: "equipment".to_string(),
                    level: ThreatLevel::High,
                    description: format!("Armor durability: {:.0}%", durability * 100.0),
                    weight: 1.0,
                });
            }
        }

        factors
    }
}

impl Default for ThreatAssessor {
    fn default() -> Self {
        Self::new(ThreatAssessorConfig::default())
    }
}