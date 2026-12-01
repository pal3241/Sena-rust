//! Risk assessment for actions.

use std::collections::HashMap;
use sena_core::identity::{AgentId, WorldPosition};
use sena_core::capability::Capability;
use sena_core::state::{AgentLocalState, RiskLevel, ThreatLevel, ThreatInfo};
use crate::validator::ActionValidator;

/// Risk assessor for evaluating action risk.
pub struct RiskAssessor {
    validator: ActionValidator,
    risk_factors: HashMap<String, RiskFactorConfig>,
}

/// Risk factor configuration.
#[derive(Debug, Clone)]
pub struct RiskFactorConfig {
    pub base_risk: RiskLevel,
    pub health_weight: f32,
    pub hunger_weight: f32,
    pub threat_weight: f32,
    pub inventory_weight: f32,
    pub durability_weight: f32,
    pub distance_weight: f32,
}

/// Risk assessment result.
#[derive(Debug, Clone)]
pub struct RiskAssessment {
    pub level: RiskLevel,
    pub score: f32,
    pub factors: Vec<RiskFactor>,
}

/// Risk factor.
#[derive(Debug, Clone)]
pub struct RiskFactor {
    pub name: String,
    pub level: RiskLevel,
    pub score: f32,
    pub description: String,
    pub mitigation: Option<String>,
}

impl RiskAssessor {
    pub fn new(validator: ActionValidator) -> Self {
        let mut risk_factors = HashMap::new();

        // Default risk configurations per action type
        risk_factors.insert("move".to_string(), RiskFactorConfig {
            base_risk: RiskLevel::Low,
            health_weight: 0.1,
            hunger_weight: 0.1,
            threat_weight: 0.3,
            inventory_weight: 0.1,
            durability_weight: 0.1,
            distance_weight: 0.3,
        });

        risk_factors.insert("mine_block".to_string(), RiskFactorConfig {
            base_risk: RiskLevel::Low,
            health_weight: 0.2,
            hunger_weight: 0.2,
            threat_weight: 0.4,
            inventory_weight: 0.1,
            durability_weight: 0.3,
            distance_weight: 0.1,
        });

        risk_factors.insert("chop_tree".to_string(), RiskFactorConfig {
            base_risk: RiskLevel::Low,
            health_weight: 0.2,
            hunger_weight: 0.2,
            threat_weight: 0.3,
            inventory_weight: 0.1,
            durability_weight: 0.3,
            distance_weight: 0.1,
        });

        risk_factors.insert("attack_entity".to_string(), RiskFactorConfig {
            base_risk: RiskLevel::High,
            health_weight: 0.3,
            hunger_weight: 0.1,
            threat_weight: 0.5,
            inventory_weight: 0.0,
            durability_weight: 0.2,
            distance_weight: 0.1,
        });

        risk_factors.insert("retreat".to_string(), RiskFactorConfig {
            base_risk: RiskLevel::Low,
            health_weight: 0.1,
            hunger_weight: 0.1,
            threat_weight: 0.2,
            inventory_weight: 0.0,
            durability_weight: 0.0,
            distance_weight: 0.4,
        });

        risk_factors.insert("eat_food".to_string(), RiskFactorConfig {
            base_risk: RiskLevel::None,
            health_weight: 0.0,
            hunger_weight: 0.0,
            threat_weight: 0.0,
            inventory_weight: 0.0,
            durability_weight: 0.0,
            distance_weight: 0.0,
        });

        risk_factors.insert("deposit_items".to_string(), RiskFactorConfig {
            base_risk: RiskLevel::None,
            health_weight: 0.0,
            hunger_weight: 0.0,
            threat_weight: 0.1,
            inventory_weight: 0.0,
            durability_weight: 0.0,
            distance_weight: 0.1,
        });

        Self {
            validator,
            risk_factors,
        }
    }

    /// Assess risk for an action.
    pub async fn assess(
        &self,
        agent_id: AgentId,
        action_type: &str,
        target: Option<&str>,
        parameters: &serde_json::Value,
        state: &AgentLocalState,
    ) -> RiskAssessment {
        let config = self.risk_factors.get(action_type)
            .cloned()
            .unwrap_or_else(|| RiskFactorConfig {
                base_risk: RiskLevel::Moderate,
                health_weight: 0.2,
                hunger_weight: 0.2,
                threat_weight: 0.3,
                inventory_weight: 0.1,
                durability_weight: 0.1,
                distance_weight: 0.1,
            });

        let mut factors = Vec::new();
        let mut total_score = config.base_risk as u8 as f32;

        // Health risk factor
        let health_ratio = state.health_ratio();
        if health_ratio < 0.3 {
            let score = (1.0 - health_ratio) * config.health_weight * 10.0;
            total_score += score;
            factors.push(RiskFactor {
                name: "health".to_string(),
                level: risk_score_to_level(score),
                score,
                description: format!("Health critical: {:.0}%", health_ratio * 100.0),
                mitigation: Some("Heal or retreat".to_string()),
            });
        } else if health_ratio < 0.5 {
            let score = (0.5 - health_ratio) * config.health_weight * 5.0;
            total_score += score;
            factors.push(RiskFactor {
                name: "health".to_string(),
                level: risk_score_to_level(score),
                score,
                description: format!("Health low: {:.0}%", health_ratio * 100.0),
                mitigation: Some("Monitor health".to_string()),
            });
        }

        // Hunger risk factor
        let hunger_ratio = state.hunger_ratio();
        if hunger_ratio < 0.3 {
            let score = (1.0 - hunger_ratio) * config.hunger_weight * 10.0;
            total_score += score;
            factors.push(RiskFactor {
                name: "hunger".to_string(),
                level: risk_score_to_level(score),
                score,
                description: format!("Hunger critical: {:.0}%", hunger_ratio * 100.0),
                mitigation: Some("Eat food".to_string()),
            });
        } else if hunger_ratio < 0.5 {
            let score = (0.5 - hunger_ratio) * config.hunger_weight * 5.0;
            total_score += score;
            factors.push(RiskFactor {
                name: "hunger".to_string(),
                level: risk_score_to_level(score),
                score,
                description: format!("Hunger low: {:.0}%", hunger_ratio * 100.0),
                mitigation: Some("Find food soon".to_string()),
            });
        }

        // Threat risk factor
        if state.threat_level >= ThreatLevel::Critical {
            let score = config.threat_weight * 10.0;
            total_score += score;
            factors.push(RiskFactor {
                name: "threat".to_string(),
                level: RiskLevel::Critical,
                score,
                description: "Critical threat detected".to_string(),
                mitigation: Some("Immediate retreat".to_string()),
            });
        } else if state.threat_level >= ThreatLevel::High {
            let score = config.threat_weight * 7.0;
            total_score += score;
            factors.push(RiskFactor {
                name: "threat".to_string(),
                level: RiskLevel::High,
                score,
                description: "High threat level".to_string(),
                mitigation: Some("Prepare for combat or retreat".to_string()),
            });
        } else if state.threat_level >= ThreatLevel::Moderate {
            let score = config.threat_weight * 4.0;
            total_score += score;
            factors.push(RiskFactor {
                name: "threat".to_string(),
                level: RiskLevel::Moderate,
                score,
                description: "Moderate threat level".to_string(),
                mitigation: Some("Stay alert".to_string()),
            });
        }

        // Inventory risk factor
        if state.inventory.is_full() {
            let score = config.inventory_weight * 5.0;
            total_score += score;
            factors.push(RiskFactor {
                name: "inventory".to_string(),
                level: risk_score_to_level(score),
                score,
                description: "Inventory full".to_string(),
                mitigation: Some("Deposit items".to_string()),
            });
        }

        // Durability risk factor
        if let Some(durability) = state.equipment.armor_durability_avg() {
            if durability < 0.2 {
                let score = (1.0 - durability) * config.durability_weight * 10.0;
                total_score += score;
                factors.push(RiskFactor {
                    name: "durability".to_string(),
                    level: risk_score_to_level(score),
                    score,
                    description: format!("Armor durability critical: {:.0}%", durability * 100.0),
                    mitigation: Some("Repair or replace armor".to_string()),
                });
            } else if durability < 0.5 {
                let score = (0.5 - durability) * config.durability_weight * 5.0;
                total_score += score;
                factors.push(RiskFactor {
                    name: "durability".to_string(),
                    level: risk_score_to_level(score),
                    score,
                    description: format!("Armor durability low: {:.0}%", durability * 100.0),
                    mitigation: Some("Monitor durability".to_string()),
                });
            }
        }

        // Distance risk factor (if target provided)
        if let Some(target_str) = target {
            if let Ok(target_pos) = serde_json::from_str::<WorldPosition>(target_str) {
                let distance = state.position.distance_to(&target_pos);
                if distance > 100.0 {
                    let score = (distance / 1000.0) * config.distance_weight * 10.0;
                    total_score += score.min(config.distance_weight * 10.0);
                    factors.push(RiskFactor {
                        name: "distance".to_string(),
                        level: risk_score_to_level(score),
                        score,
                        description: format!("Target far away: {:.0} blocks", distance),
                        mitigation: Some("Consider closer target or prepare for long journey".to_string()),
                    });
                }
            }
        }

        let level = risk_score_to_level(total_score);

        RiskAssessment {
            level,
            score: total_score,
            factors,
        }
    }

    /// Get risk factor config for action.
    pub fn get_risk_config(&self, action_type: &str) -> Option<&RiskFactorConfig> {
        self.risk_factors.get(action_type)
    }
}

/// Convert risk score to risk level.
fn risk_score_to_level(score: f32) -> RiskLevel {
    match score as u8 {
        0 => RiskLevel::None,
        1..=2 => RiskLevel::Low,
        3..=5 => RiskLevel::Moderate,
        6..=8 => RiskLevel::High,
        _ => RiskLevel::Critical,
    }
}