//! Risk evaluator for action risk assessment.

use std::collections::HashMap;
use sena_core::identity::{AgentId, WorldPosition};
use sena_core::capability::Capability;
use sena_core::state::{AgentLocalState, RiskLevel};
use sena_core::error::CoreError;
use sena_threat::{ThreatAssessor, ThreatAssessment, ThreatLevel};
use crate::factors::{RiskFactorEvaluator, RiskFactorConfig};

/// Risk evaluator for assessing action risk.
pub struct RiskEvaluator {
    threat_assessor: ThreatAssessor,
    factor_evaluators: HashMap<String, Box<dyn RiskFactorEvaluator>>,
    config: RiskEvaluatorConfig,
}

/// Risk evaluator configuration.
#[derive(Debug, Clone)]
pub struct RiskEvaluatorConfig {
    pub base_risk_levels: HashMap<String, RiskLevel>,
    pub health_weight: f32,
    pub hunger_weight: f32,
    pub threat_weight: f32,
    pub inventory_weight: f32,
    pub durability_weight: f32,
    pub distance_weight: f32,
    pub capability_weight: f32,
}

impl Default for RiskEvaluatorConfig {
    fn default() -> Self {
        let mut base_risk = HashMap::new();
        base_risk.insert("move".to_string(), RiskLevel::Low);
        base_risk.insert("mine_block".to_string(), RiskLevel::Low);
        base_risk.insert("chop_tree".to_string(), RiskLevel::Low);
        base_risk.insert("dig".to_string(), RiskLevel::Low);
        base_risk.insert("craft_item".to_string(), RiskLevel::Low);
        base_risk.insert("smelt_item".to_string(), RiskLevel::Low);
        base_risk.insert("eat_food".to_string(), RiskLevel::None);
        base_risk.insert("heal".to_string(), RiskLevel::None);
        base_risk.insert("attack_entity".to_string(), RiskLevel::High);
        base_risk.insert("retreat".to_string(), RiskLevel::Low);
        base_risk.insert("deposit_items".to_string(), RiskLevel::None);
        base_risk.insert("send_chat".to_string(), RiskLevel::None);
        base_risk.insert("request_help".to_string(), RiskLevel::Low);
        base_risk.insert("offer_help".to_string(), RiskLevel::Low);
        base_risk.insert("request_handoff".to_string(), RiskLevel::Moderate);
        base_risk.insert("wait".to_string(), RiskLevel::None);
        base_risk.insert("follow_path".to_string(), RiskLevel::Low);

        Self {
            base_risk_levels: base_risk,
            health_weight: 1.5,
            hunger_weight: 1.0,
            threat_weight: 2.0,
            inventory_weight: 0.5,
            durability_weight: 1.0,
            distance_weight: 0.5,
            capability_weight: 1.0,
        }
    }
}

/// Risk assessment result.
#[derive(Debug, Clone)]
pub struct RiskAssessment {
    pub overall_level: RiskLevel,
    pub score: f32,
    pub factors: Vec<RiskFactorDetail>,
    pub base_risk: RiskLevel,
    pub mitigation_suggestions: Vec<String>,
}

/// Risk factor detail.
#[derive(Debug, Clone)]
pub struct RiskFactorDetail {
    pub name: String,
    pub level: RiskLevel,
    pub score: f32,
    pub description: String,
    pub mitigation: Option<String>,
}

impl RiskEvaluator {
    pub fn new(config: RiskEvaluatorConfig) -> Self {
        let mut evaluator = Self {
            threat_assessor: ThreatAssessor::default(),
            factor_evaluators: HashMap::new(),
            config,
        };

        // Register default factor evaluators
        evaluator.register_factor("health", Box::new(HealthRiskFactor));
        evaluator.register_factor("hunger", Box::new(HungerRiskFactor));
        evaluator.register_factor("threat", Box::new(ThreatRiskFactor));
        evaluator.register_factor("inventory", Box::new(InventoryRiskFactor));
        evaluator.register_factor("durability", Box::new(DurabilityRiskFactor));
        evaluator.register_factor("distance", Box::new(DistanceRiskFactor));
        evaluator.register_factor("capability", Box::new(CapabilityRiskFactor));

        evaluator
    }

    pub fn register_factor(&mut self, name: impl Into<String>, evaluator: Box<dyn RiskFactorEvaluator>) {
        self.factor_evaluators.insert(name.into(), evaluator);
    }

    /// Evaluate risk for an action.
    pub async fn evaluate(
        &mut self,
        agent_state: &AgentLocalState,
        action_type: &str,
        target: Option<&str>,
        parameters: &serde_json::Value,
    ) -> Result<RiskAssessment, CoreError> {
        // Get base risk for action
        let base_risk = self.config.base_risk_levels.get(action_type)
            .cloned()
            .unwrap_or(RiskLevel::Moderate);

        // Assess threats
        let threat_assessment = self.threat_assessor.assess(agent_state).await?;

        // Evaluate all factors
        let mut factors = Vec::new();
        let mut total_score = base_risk as u8 as f32;

        for (name, evaluator) in &self.factor_evaluators {
            let factor_result = evaluator.evaluate(agent_state, action_type, target, parameters).await?;
            total_score += factor_result.score;
            factors.push(RiskFactorDetail {
                name: name.clone(),
                level: factor_result.level,
                score: factor_result.score,
                description: factor_result.description,
                mitigation: factor_result.mitigation,
            });
        }

        // Apply threat assessment modifiers
        total_score += self.threat_modifier(&threat_assessment);

        let overall_level = self.score_to_level(total_score);

        // Generate mitigation suggestions
        let mitigation_suggestions = self.generate_mitigations(&factors, &threat_assessment);

        Ok(RiskAssessment {
            overall_level,
            score: total_score,
            factors,
            base_risk,
            mitigation_suggestions,
        })
    }

    fn threat_modifier(&self, assessment: &ThreatAssessment) -> f32 {
        match assessment.overall_level {
            ThreatLevel::Critical => 4.0,
            ThreatLevel::High => 2.5,
            ThreatLevel::Moderate => 1.0,
            ThreatLevel::Low => 0.3,
            ThreatLevel::Safe => 0.0,
        }
    }

    fn score_to_level(&self, score: f32) -> RiskLevel {
        match score as u8 {
            0 => RiskLevel::None,
            1..=2 => RiskLevel::Low,
            3..=5 => RiskLevel::Moderate,
            6..=8 => RiskLevel::High,
            _ => RiskLevel::Critical,
        }
    }

    fn generate_mitigations(
        &self,
        factors: &[RiskFactorDetail],
        threat_assessment: &ThreatAssessment,
    ) -> Vec<String> {
        let mut suggestions = Vec::new();

        for factor in factors {
            if let Some(mitigation) = &factor.mitigation {
                suggestions.push(mitigation.clone());
            }
        }

        match threat_assessment.recommendation {
            sena_threat::assessor::ThreatRecommendation::Retreat => {
                suggestions.push("Retreat to safety".to_string());
            }
            sena_threat::assessor::ThreatRecommendation::Emergency => {
                suggestions.push("Emergency survival mode".to_string());
            }
            sena_threat::assessor::ThreatRecommendation::Reposition => {
                suggestions.push("Reposition to safer location".to_string());
            }
            _ => {}
        }

        suggestions
    }
}

/// Risk factor evaluation result.
#[derive(Debug, Clone)]
pub struct FactorResult {
    pub level: RiskLevel,
    pub score: f32,
    pub description: String,
    pub mitigation: Option<String>,
}

/// Risk factor evaluator trait.
pub trait RiskFactorEvaluator: Send + Sync {
    async fn evaluate(
        &self,
        agent_state: &AgentLocalState,
        action_type: &str,
        target: Option<&str>,
        parameters: &serde_json::Value,
    ) -> Result<FactorResult, CoreError>;
}

/// Health risk factor.
struct HealthRiskFactor;

impl RiskFactorEvaluator for HealthRiskFactor {
    async fn evaluate(
        &self,
        state: &AgentLocalState,
        _action_type: &str,
        _target: Option<&str>,
        _parameters: &serde_json::Value,
    ) -> Result<FactorResult, CoreError> {
        let health_ratio = state.health_ratio();

        let (level, score, description, mitigation) = if health_ratio < 0.2 {
            (RiskLevel::Critical, 4.0, format!("Health critical: {:.0}%", health_ratio * 100.0), Some("Immediate healing required".to_string()))
        } else if health_ratio < 0.3 {
            (RiskLevel::High, 3.0, format!("Health very low: {:.0}%", health_ratio * 100.0), Some("Heal immediately".to_string()))
        } else if health_ratio < 0.5 {
            (RiskLevel::Moderate, 1.5, format!("Health low: {:.0}%", health_ratio * 100.0), Some("Heal when safe".to_string()))
        } else if health_ratio < 0.7 {
            (RiskLevel::Low, 0.5, format!("Health moderate: {:.0}%", health_ratio * 100.0), None)
        } else {
            (RiskLevel::None, 0.0, "Health good".to_string(), None)
        };

        Ok(FactorResult {
            level,
            score,
            description,
            mitigation,
        })
    }
}

/// Hunger risk factor.
struct HungerRiskFactor;

impl RiskFactorEvaluator for HungerRiskFactor {
    async fn evaluate(
        &self,
        state: &AgentLocalState,
        _action_type: &str,
        _target: Option<&str>,
        _parameters: &serde_json::Value,
    ) -> Result<FactorResult, CoreError> {
        let hunger_ratio = state.hunger_ratio();

        let (level, score, description, mitigation) = if hunger_ratio < 0.2 {
            (RiskLevel::Critical, 3.5, format!("Hunger critical: {:.0}%", hunger_ratio * 100.0), Some("Eat immediately".to_string()))
        } else if hunger_ratio < 0.3 {
            (RiskLevel::High, 2.5, format!("Hunger very low: {:.0}%", hunger_ratio * 100.0), Some("Eat immediately".to_string()))
        } else if hunger_ratio < 0.5 {
            (RiskLevel::Moderate, 1.0, format!("Hunger low: {:.0}%", hunger_ratio * 100.0), Some("Eat soon".to_string()))
        } else if hunger_ratio < 0.7 {
            (RiskLevel::Low, 0.3, format!("Hunger moderate: {:.0}%", hunger_ratio * 100.0), None)
        } else {
            (RiskLevel::None, 0.0, "Hunger good".to_string(), None)
        };

        Ok(FactorResult {
            level,
            score,
            description,
            mitigation,
        })
    }
}

/// Threat risk factor.
struct ThreatRiskFactor;

impl RiskFactorEvaluator for ThreatRiskFactor {
    async fn evaluate(
        &self,
        state: &AgentLocalState,
        _action_type: &str,
        _target: Option<&str>,
        _parameters: &serde_json::Value,
    ) -> Result<FactorResult, CoreError> {
        let threat_level = state.threat_level;
        let threat_count = state.active_threats.len();

        let (level, score, description, mitigation) = match threat_level {
            sena_core::state::ThreatLevel::Critical => (
                RiskLevel::Critical,
                4.0,
                format!("Critical threat from {} entities", threat_count),
                Some("Immediate retreat".to_string()),
            ),
            sena_core::state::ThreatLevel::High => (
                RiskLevel::High,
                3.0,
                format!("High threat from {} entities", threat_count),
                Some("Retreat or prepare combat".to_string()),
            ),
            sena_core::state::ThreatLevel::Moderate => (
                RiskLevel::Moderate,
                1.5,
                format!("Moderate threat from {} entities", threat_count),
                Some("Reposition or prepare".to_string()),
            ),
            sena_core::state::ThreatLevel::Low => (
                RiskLevel::Low,
                0.5,
                format!("Low threat from {} entities", threat_count),
                None,
            ),
            sena_core::state::ThreatLevel::Safe => (
                RiskLevel::None,
                0.0,
                "No threats detected".to_string(),
                None,
            ),
        };

        Ok(FactorResult {
            level,
            score,
            description,
            mitigation,
        })
    }
}

/// Inventory risk factor.
struct InventoryRiskFactor;

impl RiskFactorEvaluator for InventoryRiskFactor {
    async fn evaluate(
        &self,
        state: &AgentLocalState,
        action_type: &str,
        _target: Option<&str>,
        _parameters: &serde_json::Value,
    ) -> Result<FactorResult, CoreError> {
        // Actions that produce items are riskier when inventory is full
        let produces_items = matches!(action_type, "mine_block" | "chop_tree" | "dig" | "gather_plants" | "craft_item" | "smelt_item" | "kill_entity");
        
        if state.inventory.is_full() && produces_items {
            Ok(FactorResult {
                level: RiskLevel::High,
                score: 2.0,
                description: "Inventory full - cannot collect items".to_string(),
                mitigation: Some("Deposit items first".to_string()),
            })
        } else if state.inventory.is_full() {
            Ok(FactorResult {
                level: RiskLevel::Moderate,
                score: 1.0,
                description: "Inventory full".to_string(),
                mitigation: Some("Manage inventory".to_string()),
            })
        } else if state.inventory.free_slots() < 4 && produces_items {
            Ok(FactorResult {
                level: RiskLevel::Moderate,
                score: 1.0,
                description: "Inventory nearly full".to_string(),
                mitigation: Some("Deposit items soon".to_string()),
            })
        } else {
            Ok(FactorResult {
                level: RiskLevel::None,
                score: 0.0,
                description: "Inventory has space".to_string(),
                mitigation: None,
            })
        }
    }
}

/// Durability risk factor.
struct DurabilityRiskFactor;

impl RiskFactorEvaluator for DurabilityRiskFactor {
    async fn evaluate(
        &self,
        state: &AgentLocalState,
        action_type: &str,
        _target: Option<&str>,
        _parameters: &serde_json::Value,
    ) -> Result<FactorResult, CoreError> {
        // Actions that use tools/armor
        let uses_equipment = matches!(action_type, "mine_block" | "chop_tree" | "dig" | "attack_entity" | "farm_crops");

        if let Some(durability) = state.equipment.armor_durability_avg() {
            let (level, score, description, mitigation) = if durability < 0.15 {
                (RiskLevel::Critical, 3.0, format!("Armor nearly broken: {:.0}%", durability * 100.0), Some("Repair or replace armor".to_string()))
            } else if durability < 0.3 {
                (RiskLevel::High, 2.0, format!("Armor durability low: {:.0}%", durability * 100.0), Some("Repair armor soon".to_string()))
            } else if durability < 0.5 {
                (RiskLevel::Moderate, 1.0, format!("Armor durability moderate: {:.0}%", durability * 100.0), Some("Monitor armor".to_string()))
            } else {
                (RiskLevel::None, 0.0, "Armor durability good".to_string(), None)
            };

            Ok(FactorResult { level, score, description, mitigation })
        } else if uses_equipment {
            Ok(FactorResult {
                level: RiskLevel::Moderate,
                score: 1.0,
                description: "No armor equipped".to_string(),
                mitigation: Some("Equip armor".to_string()),
            })
        } else {
            Ok(FactorResult {
                level: RiskLevel::None,
                score: 0.0,
                description: "No equipment risk".to_string(),
                mitigation: None,
            })
        }
    }
}

/// Distance risk factor.
struct DistanceRiskFactor;

impl RiskFactorEvaluator for DistanceRiskFactor {
    async fn evaluate(
        &self,
        state: &AgentLocalState,
        _action_type: &str,
        target: Option<&str>,
        _parameters: &serde_json::Value,
    ) -> Result<FactorResult, CoreError> {
        if let Some(target_str) = target {
            if let Ok(target_pos) = serde_json::from_str::<sena_core::event::WorldPosition>(target_str) {
                let distance = state.position.distance_to(&target_pos);
                
                let (level, score, description, mitigation) = if distance > 500.0 {
                    (RiskLevel::High, 2.0, format!("Target very far: {:.0} blocks", distance), Some("Consider closer target".to_string()))
                } else if distance > 200.0 {
                    (RiskLevel::Moderate, 1.0, format!("Target far: {:.0} blocks", distance), Some("Plan route carefully".to_string()))
                } else if distance > 100.0 {
                    (RiskLevel::Low, 0.3, format!("Target distant: {:.0} blocks", distance), None)
                } else {
                    (RiskLevel::None, 0.0, format!("Target nearby: {:.0} blocks", distance), None)
                };

                Ok(FactorResult { level, score, description, mitigation })
            } else {
                Ok(FactorResult {
                    level: RiskLevel::None,
                    score: 0.0,
                    description: "Invalid target".to_string(),
                    mitigation: None,
                })
            }
        } else {
            Ok(FactorResult {
                level: RiskLevel::None,
                score: 0.0,
                description: "No target specified".to_string(),
                mitigation: None,
            })
        }
    }
}

/// Capability risk factor.
struct CapabilityRiskFactor;

impl RiskFactorEvaluator for CapabilityRiskFactor {
    async fn evaluate(
        &self,
        state: &AgentLocalState,
        action_type: &str,
        _target: Option<&str>,
        _parameters: &serde_json::Value,
    ) -> Result<FactorResult, CoreError> {
        // Check if agent has required capability for action
        let required = match action_type {
            "mine_block" => vec![sena_core::capability::Capability::MineStone],
            "chop_tree" => vec![sena_core::capability::Capability::ChopWood],
            "dig" => vec![sena_core::capability::Capability::DigDirt],
            "craft_item" => vec![sena_core::capability::Capability::CraftTools],
            "smelt_item" => vec![sena_core::capability::Capability::AutoSmelt],
            "attack_entity" => vec![sena_core::capability::Capability::MeleeCombat],
            "retreat" => vec![sena_core::capability::Capability::Walk, sena_core::capability::Capability::Pathfind],
            "eat_food" => vec![sena_core::capability::Capability::ManageHunger],
            "heal" => vec![sena_core::capability::Capability::ManageHealth],
            _ => vec![],
        };

        let missing: Vec<_> = required.iter()
            .filter(|c| !state.capabilities.has(c))
            .collect();

        if missing.is_empty() {
            Ok(FactorResult {
                level: RiskLevel::None,
                score: 0.0,
                description: "All capabilities present".to_string(),
                mitigation: None,
            })
        } else {
            Ok(FactorResult {
                level: RiskLevel::Critical,
                score: 5.0,
                description: format!("Missing capabilities: {:?}", missing),
                mitigation: Some("Acquire required capabilities".to_string()),
            })
        }
    }
}