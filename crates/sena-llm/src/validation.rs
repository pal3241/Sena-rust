//! Plan validation for LLM-generated plans.

use sena_core::identity::{TaskId, Priority};
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use crate::structured::{StructuredPlan, PlanStep, PlanConditions};

/// Plan validator.
pub struct PlanValidator {
    allowed_actions: Vec<String>,
    max_steps: usize,
}

impl PlanValidator {
    pub fn new() -> Self {
        Self {
            allowed_actions: vec![
                "move_to".to_string(),
                "mine_block".to_string(),
                "chop_tree".to_string(),
                "dig".to_string(),
                "gather_plants".to_string(),
                "craft_item".to_string(),
                "smelt_item".to_string(),
                "eat_food".to_string(),
                "heal".to_string(),
                "attack_entity".to_string(),
                "retreat".to_string(),
                "find_shelter".to_string(),
                "deposit_items".to_string(),
                "send_chat".to_string(),
                "request_help".to_string(),
                "offer_help".to_string(),
                "request_handoff".to_string(),
                "wait".to_string(),
                "follow_path".to_string(),
            ],
            max_steps: 20,
        }
    }

    pub fn with_allowed_actions(mut self, actions: Vec<String>) -> Self {
        self.allowed_actions = actions;
        self
    }

    pub fn with_max_steps(mut self, max: usize) -> Self {
        self.max_steps = max;
        self
    }

    /// Validate a plan.
    pub fn validate(&self, plan: &StructuredPlan) -> Result<(), CoreError> {
        // Check step count
        if plan.steps.len() > self.max_steps {
            return Err(CoreError::LlmResponseInvalid {
                reason: format!("Plan has {} steps, maximum is {}", plan.steps.len(), self.max_steps),
            });
        }

        // Validate each step
        for (i, step) in plan.steps.iter().enumerate() {
            self.validate_step(step, i)?;
        }

        // Validate conditions
        self.validate_conditions(&plan.conditions)?;

        // Check for required capabilities
        self.check_capabilities(plan)?;

        Ok(())
    }

    fn validate_step(&self, step: &PlanStep, index: usize) -> Result<(), CoreError> {
        // Check action is allowed
        if !self.allowed_actions.contains(&step.action) {
            return Err(CoreError::LlmResponseInvalid {
                reason: format!("Step {}: Action '{}' not in allowed actions", index, step.action),
            });
        }

        // Check preconditions are strings
        for precond in &step.preconditions {
            if precond.is_empty() {
                return Err(CoreError::LlmResponseInvalid {
                    reason: format!("Step {}: Empty precondition", index),
                });
            }
        }

        // Check expected outcome
        if step.expected_outcome.is_empty() {
            return Err(CoreError::LlmResponseInvalid {
                reason: format!("Step {}: Missing expected outcome", index),
            });
        }

        Ok(())
    }

    fn validate_conditions(&self, conditions: &PlanConditions) -> Result<(), CoreError> {
        if conditions.minimum_health < 0.0 || conditions.minimum_health > 1.0 {
            return Err(CoreError::LlmResponseInvalid {
                reason: "minimum_health must be between 0.0 and 1.0".to_string(),
            });
        }

        if conditions.minimum_hunger < 0.0 || conditions.minimum_hunger > 1.0 {
            return Err(CoreError::LlmResponseInvalid {
                reason: "minimum_hunger must be between 0.0 and 1.0".to_string(),
            });
        }

        Ok(())
    }

    fn check_capabilities(&self, plan: &StructuredPlan) -> Result<(), CoreError> {
        // In real implementation, check against agent capabilities
        // For now, just validate capability names are known
        for cap in &plan.conditions.required_capabilities {
            // Would check against known capabilities
        }
        Ok(())
    }

    /// Validate plan against agent state.
    pub fn validate_against_state(&self, plan: &StructuredPlan, agent_state: &AgentLocalState) -> Result<(), CoreError> {
        self.validate(plan)?;

        // Check health condition
        if agent_state.health / agent_state.max_health < plan.conditions.minimum_health {
            return Err(CoreError::LlmResponseInvalid {
                reason: format!("Agent health {:.0}% below minimum {:.0}%",
                    agent_state.health / agent_state.max_health * 100.0,
                    plan.conditions.minimum_health * 100.0),
            });
        }

        // Check hunger condition
        if agent_state.hunger / agent_state.max_hunger < plan.conditions.minimum_hunger {
            return Err(CoreError::LlmResponseInvalid {
                reason: format!("Agent hunger {:.0}% below minimum {:.0}%",
                    agent_state.hunger / agent_state.max_hunger * 100.0,
                    plan.conditions.minimum_hunger * 100.0),
            });
        }

        // Check required items
        for item in &plan.conditions.required_items {
            // Would check inventory
        }

        Ok(())
    }
}

impl Default for PlanValidator {
    fn default() -> Self {
        Self::new()
    }
}