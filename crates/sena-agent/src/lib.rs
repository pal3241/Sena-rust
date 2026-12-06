//! Agent runtime: the main loop that ticks the agent.

use std::sync::Arc;

use sena_actions::{ActionExecutor, ActionScheduler};
use sena_core::{
    ActionId, ActionPlan, ActionRequest, ActionResult, ActionStatus, AgentId, Capability,
    ClientCommand, ClientConfig, CoreError, MinecraftClientAdapter, RiskLevel, TaskId, TraceId,
};
use sena_safety::SafetyGate;

/// Result of a single agent tick.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentTick {
    pub tick_id: u64,
    pub actions_executed: usize,
    pub actions_succeeded: usize,
    pub actions_failed: usize,
}

/// Main agent runtime.
pub struct AgentRuntime {
    client: Arc<dyn MinecraftClientAdapter>,
    scheduler: Arc<ActionScheduler>,
    executor: Arc<ActionExecutor>,
    gate: Arc<SafetyGate>,
    tick_count: u64,
    running: bool,
    current_task: Option<TaskId>,
}

impl AgentRuntime {
    pub fn new(
        _config: ClientConfig,
        client: Arc<dyn MinecraftClientAdapter>,
        scheduler: Arc<ActionScheduler>,
        executor: Arc<ActionExecutor>,
    ) -> Self {
        let gate = Arc::new(SafetyGate::default());
        Self {
            client,
            scheduler,
            executor,
            gate,
            tick_count: 0,
            running: false,
            current_task: None,
        }
    }

    /// Run a single tick of the agent.
    pub async fn tick(&mut self) -> Result<AgentTick, CoreError> {
        self.tick_count += 1;
        self.running = true;

        let mut actions_executed = 0;
        let mut actions_succeeded = 0;
        let mut actions_failed = 0;

        // Get pending actions from scheduler
        let pending = self.scheduler.pending_actions();

        for action_id in pending {
            if let Some((request, plan)) = self.scheduler.get_action(action_id) {
                self.scheduler.mark_running(action_id);
                actions_executed += 1;

                let result = self.executor.execute(&plan).await?;
                self.scheduler.mark_completed(action_id, result.clone());

                match result.status {
                    ActionStatus::Succeeded => actions_succeeded += 1,
                    ActionStatus::Failed | ActionStatus::Rejected | ActionStatus::Cancelled => {
                        actions_failed += 1
                    }
                    _ => {}
                }
            }
        }

        Ok(AgentTick {
            tick_id: self.tick_count,
            actions_executed,
            actions_succeeded,
            actions_failed,
        })
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn tick_count(&self) -> u64 {
        self.tick_count
    }

    pub fn submit_action(
        &self,
        request: ActionRequest,
        plan: ActionPlan,
    ) -> Result<ActionId, CoreError> {
        self.scheduler
            .submit(request, plan)
            .map_err(|e| CoreError::Internal(e.to_string()))
    }

    pub fn cancel_action(&self, action_id: ActionId) -> Result<(), CoreError> {
        self.scheduler
            .cancel(action_id)
            .map_err(|e| CoreError::Internal(e.to_string()))
    }
}
