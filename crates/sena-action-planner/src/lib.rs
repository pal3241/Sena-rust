//! Action planner: turns action requests into concrete plans.

use sena_core::{
    ActionPlan, ActionRequest, ActionStep, ClientCommand, CoreError, RiskLevel, TaskId,
};

/// Plans an action request into an executable plan.
pub struct ActionPlanner;

impl ActionPlanner {
    pub fn new() -> Self {
        Self
    }

    /// Plan an action request into an action plan.
    pub fn plan(&self, request: &ActionRequest) -> Result<ActionPlan, CoreError> {
        let mut plan = ActionPlan::new(request.action_id);
        plan.risk_estimate = request.risk;

        // Simple planner: just create a single step based on action type
        let command = match request.action_type.as_str() {
            "move_to" => ClientCommand::MoveTo {
                target: sena_core::WorldPosition::new(0.0, 0.0, 0.0), // Placeholder
            },
            "mine_block" => ClientCommand::MineBlock {
                position: sena_core::BlockPosition::new(0, 0, 0),
            },
            "chat" => ClientCommand::Chat {
                message: "Hello".to_string(),
            },
            "attack_entity" => ClientCommand::AttackEntity { entity_id: 0 },
            "interact_entity" => ClientCommand::InteractEntity { entity_id: 0 },
            "use_item" => ClientCommand::UseItem {
                item: sena_core::ItemIdentifier::new("minecraft:diamond_sword"),
            },
            _ => {
                return Err(CoreError::Unsupported(format!(
                    "unknown action type: {}",
                    request.action_type
                )));
            }
        };

        plan.steps.push(ActionStep {
            step_id: 0,
            command,
            timeout_ms: 30_000,
        });

        Ok(plan)
    }
}

impl Default for ActionPlanner {
    fn default() -> Self {
        Self::new()
    }
}
