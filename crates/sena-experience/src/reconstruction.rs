//! Experience context reconstruction.

use sena_core::identity::{ExperienceId, AgentId, TaskId, GroupId};
use sena_core::event::ExperienceType;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;

/// Context reconstruction for experiences.
pub struct ContextReconstructor {
    // Reconstructs context from experience records
}

impl ContextReconstructor {
    pub fn new() -> Self {
        Self {}
    }

    /// Reconstruct context from experience.
    pub fn reconstruct(
        &self,
        experience: &ExperienceRecord,
        agent_state: &AgentLocalState,
    ) -> Result<ReconstructedContext, CoreError> {
        let pre_conditions = self.extract_pre_conditions(experience, agent_state);
        let during_conditions = self.extract_during_conditions(experience);
        let post_conditions = self.extract_post_conditions(experience);

        Ok(ReconstructedContext {
            experience_id: experience.experience_id,
            pre_conditions,
            during_conditions,
            post_conditions,
            causal_factors: self.identify_causal_factors(experience),
        })
    }

    fn extract_pre_conditions(
        &self,
        experience: &ExperienceRecord,
        agent_state: &AgentLocalState,
    ) -> PreConditions {
        PreConditions {
            agent_health: agent_state.health_ratio(),
            agent_hunger: agent_state.hunger_ratio(),
            agent_position: agent_state.position,
            inventory_space: agent_state.inventory.free_slots() as u32,
            active_threats: agent_state.active_threats.len() as u32,
            current_task: experience.task_id,
            equipment_durability: agent_state.equipment.armor_durability_avg(),
        }
    }

    fn extract_during_conditions(
        &self,
        experience: &ExperienceRecord,
    ) -> DuringConditions {
        let mut actions_taken = Vec::new();
        let mut resources_consumed = std::collections::HashMap::new();
        let mut damage_taken = 0.0;

        for action in &experience.actions {
            actions_taken.push(action.action_type.clone());
            if !action.result.success {
                damage_taken += 1.0;
            }
        }

        DuringConditions {
            actions_taken,
            resources_consumed,
            damage_taken,
            duration_ms: experience.actions.iter().map(|a| a.duration_ms).sum(),
        }
    }

    fn extract_post_conditions(
        &self,
        experience: &ExperienceRecord,
    ) -> PostConditions {
        PostConditions {
            success: experience.outcome.success,
            health_change: 0.0, // Would calculate from pre/post
            hunger_change: 0.0,
            inventory_changes: Vec::new(),
            experience_gained: experience.outcome.reward.max(0.0),
        }
    }

    fn identify_causal_factors(
        &self,
        experience: &ExperienceRecord,
    ) -> Vec<CausalFactor> {
        let mut factors = Vec::new();

        // Check if health was a factor
        if experience.context.agent_state.health_ratio() < 0.3 {
            factors.push(CausalFactor {
                factor: "low_health".to_string(),
                influence: 0.8,
                description: "Agent health was critically low".to_string(),
            });
        }

        // Check if hunger was a factor
        if experience.context.agent_state.hunger_ratio() < 0.3 {
            factors.push(CausalFactor {
                factor: "low_hunger".to_string(),
                influence: 0.6,
                description: "Agent hunger was critically low".to_string(),
            });
        }

        // Check if threats were a factor
        if experience.context.agent_state.active_threats.len() > 0 {
            factors.push(CausalFactor {
                factor: "threats_present".to_string(),
                influence: 0.7,
                description: format!("{} active threats detected", experience.context.agent_state.active_threats.len()),
            });
        }

        factors
    }
}

/// Reconstructed context.
#[derive(Debug, Clone)]
pub struct ReconstructedContext {
    pub experience_id: ExperienceId,
    pub pre_conditions: PreConditions,
    pub during_conditions: DuringConditions,
    pub post_conditions: PostConditions,
    pub causal_factors: Vec<CausalFactor>,
}

/// Pre-conditions before experience.
#[derive(Debug, Clone)]
pub struct PreConditions {
    pub agent_health: f32,
    pub agent_hunger: f32,
    pub agent_position: sena_core::event::WorldPosition,
    pub inventory_space: u32,
    pub active_threats: u32,
    pub current_task: Option<sena_core::identity::TaskId>,
    pub equipment_durability: Option<f32>,
}

/// During conditions.
#[derive(Debug, Clone)]
pub struct DuringConditions {
    pub actions_taken: Vec<String>,
    pub resources_consumed: std::collections::HashMap<String, u32>,
    pub damage_taken: f32,
    pub duration_ms: u64,
}

/// Post-conditions after experience.
#[derive(Debug, Clone)]
pub struct PostConditions {
    pub success: bool,
    pub health_change: f32,
    pub hunger_change: f32,
    pub inventory_changes: Vec<InventoryChange>,
    pub experience_gained: f32,
}

/// Inventory change.
#[derive(Debug, Clone)]
pub struct InventoryChange {
    pub item: String,
    pub delta: i32,
}

/// Causal factor.
#[derive(Debug, Clone)]
pub struct CausalFactor {
    pub factor: String,
    pub influence: f32,
    pub description: String,
}

impl Default for ContextReconstructor {
    fn default() -> Self {
        Self::new()
    }
}