//! Action plan validator.

use sena_core::identity::{TaskId, ActionId};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_safety::SafetyGate;
use sena_risk::RiskEvaluator;
use crate::planner::{ActionPlan, ActionStep, PlanStatus};

/// Action plan validator.
pub struct PlanValidator {
    safety_gate: Arc<SafetyGate>,
    risk_evaluator: Arc<tokio::sync::RwLock<RiskEvaluator>>,
    config: ValidatorConfig,
}

/// Validator configuration.
#[derive(Debug, Clone)]
pub struct ValidatorConfig {
    pub validate_preconditions: bool,
    pub validate_safety: bool,
    pub validate_risk: bool,
    pub max_risk_level: sena_core::state::RiskLevel,
}

impl Default for ValidatorConfig {
    fn default() -> Self {
        Self {
            validate_preconditions: true,
            validate_safety: true,
            validate_risk: true,
            max_risk_level: sena_core::state::RiskLevel::High,
        }
    }
}

impl PlanValidator {
    pub fn new(
        safety_gate: Arc<SafetyGate>,
        risk_evaluator: Arc<tokio::sync::RwLock<RiskEvaluator>>,
        config: ValidatorConfig,
    ) -> Self {
        Self {
            safety_gate,
            risk_evaluator,
            config,
        }
    }

    /// Validate an action plan.
    pub async fn validate(
        &self,
        plan: &ActionPlan,
        agent_state: &AgentLocalState,
    ) -> Result<ValidationResult, CoreError> {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Validate plan structure
        self.validate_structure(plan, &mut errors, &mut warnings);

        // Validate preconditions
        if self.config.validate_preconditions {
            self.validate_preconditions(plan, agent_state, &mut errors, &mut warnings).await?;
        }

        // Validate safety
        if self.config.validate_safety {
            self.validate_safety(plan, agent_state, &mut errors, &mut warnings).await?;
        }

        // Validate risk
        if self.config.validate_risk {
            self.validate_risk(plan, agent_state, &mut errors, &mut warnings).await?;
        }

        Ok(ValidationResult {
            valid: errors.is_empty(),
            errors,
            warnings,
        })
    }

    fn validate_structure(
        &self,
        plan: &ActionPlan,
        errors: &mut Vec<String>,
        warnings: &mut Vec<String>,
    ) {
        if plan.steps.is_empty() {
            errors.push("Plan has no steps".to_string());
        }

        if plan.timeout_at <= chrono::Utc::now() {
            errors.push("Plan timeout has already passed".to_string());
        }

        if plan.action.action_id.is_empty() {
            errors.push("Action ID is empty".to_string());
        }

        // Check for duplicate step IDs
        let mut step_ids = std::collections::HashSet::new();
        for step in &plan.steps {
            if !step_ids.insert(step.step_id) {
                errors.push(format!("Duplicate step ID: {}", step.step_id));
            }
        }
    }

    async fn validate_preconditions(
        &self,
        plan: &ActionPlan,
        agent_state: &AgentLocalState,
        errors: &mut Vec<String>,
        warnings: &mut Vec<String>,
    ) -> Result<(), CoreError> {
        for step in &plan.steps {
            for precondition in &step.preconditions {
                if !self.check_precondition(agent_state, precondition).await? {
                    if precondition.starts_with("emergency") || precondition.starts_with("critical") {
                        errors.push(format!("Step {}: Critical precondition '{}' not met", step.step_id, precondition));
                    } else {
                        warnings.push(format!("Step {}: Precondition '{}' not met", step.step_id, precondition));
                    }
                }
            }
        }
        Ok(())
    }

    async fn check_precondition(&self, state: &AgentLocalState, precondition: &str) -> Result<bool, CoreError> {
        Ok(match precondition {
            "alive" => state.is_alive(),
            "on_ground" => state.on_ground,
            "hunger_above_6" => state.hunger > 6.0,
            "in_water" => state.nearby_blocks.iter().any(|b| b.is_liquid),
            "creative_mode" => false,
            "has_pickaxe" => state.capabilities.has(&sena_core::capability::Capability::MineStone),
            "target_in_range" => true,
            "has_axe" => state.capabilities.has(&sena_core::capability::Capability::ChopWood),
            "inventory_not_full" => !state.inventory.is_full(),
            "tree_in_range" => true,
            "has_shovel" => state.capabilities.has(&sena_core::capability::Capability::DigDirt),
            "plants_in_range" => true,
            "has_hoe" => state.capabilities.has(&sena_core::capability::Capability::FarmCrops),
            "farmland_in_range" => true,
            "near_crafting_table" => true,
            "has_ingredients" => true,
            "near_furnace" => true,
            "has_fuel" => true,
            "has_input" => true,
            "near_anvil" => true,
            "has_damaged_item" => true,
            "has_repair_material" => true,
            "near_chest" => true,
            "inventory_not_empty" => !state.inventory.items.is_empty(),
            "has_weapon" => state.capabilities.has(&sena_core::capability::Capability::MeleeCombat),
            "combat_authorized" => true,
            "has_shield" => state.capabilities.has(&sena_core::capability::Capability::BlockWithShield),
            "under_attack" => state.threat_level >= sena_core::state::ThreatLevel::Moderate,
            "threat_detected" => state.active_threats.iter().any(|t| t.threat_level >= sena_core::state::ThreatLevel::Moderate),
            "hungry" => state.hunger < state.max_hunger * 0.8,
            "has_food" => true,
            "injured" => state.health < state.max_health * 0.9,
            "has_healing" => true,
            "exposed_to_danger" => state.active_threats.iter().any(|t| t.threat_level >= sena_core::state::ThreatLevel::Low),
            "in_group" => !state.group_memberships.is_empty(),
            "has_active_task" => state.current_task.is_some(),
            "has_active_path" => true,
            "need_assistance" => true,
            "has_capacity" => true,
            _ => true,
        })
    }

    async fn validate_safety(
        &self,
        plan: &ActionPlan,
        agent_state: &AgentLocalState,
        errors: &mut Vec<String>,
        warnings: &mut Vec<String>,
    ) -> Result<(), CoreError> {
        let safety_result = self.safety_gate.check(
            plan.agent_id,
            Some(plan.task_id),
            ActionId::new(),
            &plan.action.action_type,
            plan.action.target.as_deref(),
            plan.action.parameters.clone(),
            agent_state,
        ).await;

        if !safety_result.passed {
            errors.push(format!("Safety gate rejected: {}", safety_result.rejection_reason.unwrap_or_default()));
        }

        for check in &safety_result.checks {
            if !check.passed && check.severity == sena_safety::gate::CheckSeverity::Critical {
                errors.push(format!("Safety check '{}' failed: {}", check.name, check.details));
            } else if !check.passed {
                warnings.push(format!("Safety check '{}' warning: {}", check.name, check.details));
            }
        }

        Ok(())
    }

    async fn validate_risk(
        &self,
        plan: &ActionPlan,
        agent_state: &AgentLocalState,
        errors: &mut Vec<String>,
        warnings: &mut Vec<String>,
    ) -> Result<(), CoreError> {
        let mut evaluator = self.risk_evaluator.write().await;
        let risk_assessment = evaluator.evaluate(
            agent_state,
            &plan.action.action_type,
            plan.action.target.as_deref(),
            &plan.action.parameters,
        ).await?;

        if risk_assessment.overall_level > self.config.max_risk_level {
            errors.push(format!(
                "Risk level {:?} exceeds maximum allowed {:?}",
                risk_assessment.overall_level, self.config.max_risk_level
            ));
        } else if risk_assessment.overall_level == sena_core::state::RiskLevel::High {
            warnings.push(format!("High risk action: {}", plan.action.action_type));
        }

        for factor in &risk_assessment.factors {
            if factor.level == sena_core::state::RiskLevel::Critical {
                errors.push(format!("Critical risk factor '{}': {}", factor.name, factor.description));
            } else if factor.level == sena_core::state::RiskLevel::High {
                warnings.push(format!("High risk factor '{}': {}", factor.name, factor.description));
            }
        }

        Ok(())
    }
}

/// Validation result.
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl ValidationResult {
    pub fn is_valid(&self) -> bool {
        self.valid
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }
}