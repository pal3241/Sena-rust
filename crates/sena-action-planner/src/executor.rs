//! Action plan executor.

use std::sync::Arc;
use sena_core::identity::{AgentId, TaskId, ActionId};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_actions::ActionExecutor as ActionsExecutor;
use crate::planner::{ActionPlan, ActionStep, PlanStatus};

/// Action plan executor.
pub struct PlanExecutor {
    action_executor: Arc<ActionsExecutor>,
    config: ExecutorConfig,
}

/// Executor configuration.
#[derive(Debug, Clone)]
pub struct ExecutorConfig {
    pub step_timeout_ms: u64,
    pub max_total_retries: u32,
    pub abort_on_failure: bool,
}

impl Default for ExecutorConfig {
    fn default() -> Self {
        Self {
            step_timeout_ms: 30000,
            max_total_retries: 3,
            abort_on_failure: true,
        }
    }
}

impl PlanExecutor {
    pub fn new(action_executor: Arc<ActionsExecutor>, config: ExecutorConfig) -> Self {
        Self {
            action_executor,
            config,
        }
    }

    /// Execute an action plan.
    pub async fn execute(
        &self,
        agent_id: AgentId,
        task_id: TaskId,
        plan: &mut ActionPlan,
        agent_state: &AgentLocalState,
    ) -> Result<PlanExecutionResult, CoreError> {
        plan.status = PlanStatus::Executing;

        let mut results = Vec::new();
        let mut total_duration = std::time::Duration::default();
        let start_time = std::time::Instant::now();

        for step in &mut plan.steps {
            let step_start = std::time::Instant::now();
            let mut step_result = StepExecutionResult {
                step_id: step.step_id,
                action_type: step.action_type.clone(),
                success: false,
                result: None,
                error: None,
                duration_ms: 0,
                retries: 0,
            };

            for attempt in 0..=step.max_retries {
                step.retry_count = attempt;

                // Check preconditions
                if let Err(e) = self.check_preconditions(&step, agent_state).await {
                    step_result.error = Some(e.to_string());
                    continue;
                }

                // Execute action with timeout
                let action_result = tokio::time::timeout(
                    std::time::Duration::from_millis(step.timeout_ms),
                    self.execute_action(&step, agent_state),
                ).await;

                match action_result {
                    Ok(Ok(result)) => {
                        step_result.success = result.success;
                        step_result.result = Some(result);
                        step_result.duration_ms = step_start.elapsed().as_millis() as u64;
                        break;
                    }
                    Ok(Err(e)) => {
                        step_result.error = Some(e.to_string());
                        if attempt < step.max_retries {
                            tokio::time::sleep(std::time::Duration::from_millis(1000 * (attempt + 1) as u64)).await;
                        }
                    }
                    Err(_) => {
                        step_result.error = Some("Action timeout".to_string());
                        if attempt < step.max_retries {
                            tokio::time::sleep(std::time::Duration::from_millis(1000 * (attempt + 1) as u64)).await;
                        }
                    }
                }
            }

            step_result.retries = step.retry_count;
            results.push(step_result.clone());
            total_duration += step_start.elapsed();

            // Check if plan should abort
            if !step_result.success && self.config.abort_on_failure {
                plan.status = PlanStatus::Failed;
                break;
            }
        }

        // Determine final status
        let all_success = results.iter().all(|r| r.success);
        plan.status = if all_success {
            PlanStatus::Completed
        } else if results.iter().any(|r| r.success) {
            PlanStatus::Completed // Partial success
        } else {
            PlanStatus::Failed
        };

        Ok(PlanExecutionResult {
            plan_id: plan.plan_id,
            task_id: plan.task_id,
            status: plan.status,
            steps: results,
            total_duration_ms: start_time.elapsed().as_millis() as u64,
            completed_at: chrono::Utc::now(),
        })
    }

    async fn check_preconditions(&self, step: &ActionStep, agent_state: &AgentLocalState) -> Result<(), CoreError> {
        for precondition in &step.preconditions {
            match precondition.as_str() {
                "alive" => {
                    if !agent_state.is_alive() {
                        return Err(CoreError::InvalidInput {
                            field: "precondition".to_string(),
                            reason: "Agent is not alive".to_string(),
                        });
                    }
                }
                "has_food" => {
                    // Would check inventory
                }
                "has_pickaxe" => {
                    if !agent_state.capabilities.has(&sena_core::capability::Capability::MineStone) {
                        return Err(CoreError::InsufficientCapability {
                            capability: "MineStone".to_string(),
                            required: 10,
                            actual: 0,
                        });
                    }
                }
                "inventory_not_full" => {
                    if agent_state.inventory.is_full() {
                        return Err(CoreError::InvalidInput {
                            field: "precondition".to_string(),
                            reason: "Inventory is full".to_string(),
                        });
                    }
                }
                "not_in_combat" => {
                    if agent_state.threat_level >= sena_core::state::ThreatLevel::High {
                        return Err(CoreError::InvalidInput {
                            field: "precondition".to_string(),
                            reason: "Agent in combat".to_string(),
                        });
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    async fn execute_action(&self, step: &ActionStep, agent_state: &AgentLocalState) -> Result<sena_actions::executor::ActionResult, CoreError> {
        // Execute action via action executor
        self.action_executor.execute(
            agent_state.agent_id,
            plan.task_id,
            &step.action_type,
            step.parameters.clone(),
            agent_state.clone(),
        ).await
    }
}

/// Plan execution result.
#[derive(Debug, Clone)]
pub struct PlanExecutionResult {
    pub plan_id: uuid::Uuid,
    pub task_id: TaskId,
    pub status: PlanStatus,
    pub steps: Vec<StepExecutionResult>,
    pub total_duration_ms: u64,
    pub completed_at: chrono::DateTime<chrono::Utc>,
}

/// Step execution result.
#[derive(Debug, Clone)]
pub struct StepExecutionResult {
    pub step_id: usize,
    pub action_type: String,
    pub success: bool,
    pub result: Option<sena_actions::executor::ActionResult>,
    pub error: Option<String>,
    pub duration_ms: u64,
    pub retries: u32,
}