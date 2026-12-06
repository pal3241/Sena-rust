//! Action executor: runs action plans against the Minecraft client.

use std::sync::Arc;

use chrono::Utc;
use sena_core::{
    ActionId, ActionPlan, ActionResult, ActionStatus, ClientCommand, ClientError,
    MinecraftClientAdapter, SafetyContext, SafetyDecision,
};
use sena_safety::SafetyGate;

/// Executes action plans against a Minecraft client adapter.
pub struct ActionExecutor {
    client: Arc<dyn MinecraftClientAdapter>,
    gate: Arc<SafetyGate>,
}

impl ActionExecutor {
    pub fn new(client: Arc<dyn MinecraftClientAdapter>, gate: Arc<SafetyGate>) -> Self {
        Self { client, gate }
    }

    /// Execute an action plan.
    ///
    /// Returns an `ActionResult` with the final status.
    pub async fn execute(&self, plan: &ActionPlan) -> Result<ActionResult, ClientError> {
        let mut result = ActionResult::new(
            plan.action_id,
            ActionStatus::Running,
            sena_core::TraceId::new(),
        );

        // Re-evaluate safety at execution time
        let context = SafetyContext::default();
        let request =
            sena_core::ActionRequest::new(sena_core::AgentId::new(), sena_core::Capability::Mine)
                .with_action_type("mine_block")
                .with_risk(plan.risk_estimate);
        let decision = self.gate.evaluate(&request, plan, &context);

        match decision {
            SafetyDecision::Allow => {}
            SafetyDecision::Reject { reason } => {
                result.status = ActionStatus::Rejected;
                result.error_code = Some(reason);
                return Ok(result);
            }
            SafetyDecision::RequireApproval { reason } => {
                result.status = ActionStatus::Rejected;
                result.error_code = Some(format!("requires approval: {}", reason));
                return Ok(result);
            }
            SafetyDecision::Defer { reason } => {
                result.status = ActionStatus::Deferred;
                result.error_code = Some(reason);
                return Ok(result);
            }
        }

        result.started_at = Some(Utc::now());

        // Execute each step in the plan
        for step in &plan.steps {
            let step_result = self.client.execute(step.command.clone()).await;

            match step_result {
                Ok(cmd_result) => {
                    if !cmd_result.success {
                        result.status = ActionStatus::Failed;
                        result.error_code = Some(cmd_result.message);
                        result.completed_at = Some(Utc::now());
                        return Ok(result);
                    }
                    result.observed_outcome =
                        Some(serde_json::to_value(&cmd_result).unwrap_or_default());
                }
                Err(error) => {
                    result.status = ActionStatus::Failed;
                    result.error_code = Some(error.to_string());
                    result.completed_at = Some(Utc::now());
                    return Ok(result);
                }
            }
        }

        result.status = ActionStatus::Succeeded;
        result.completed_at = Some(Utc::now());
        Ok(result)
    }
}
