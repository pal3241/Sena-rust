//! Contract tests for the action scheduler and executor.

use std::sync::Arc;

use sena_actions::{ActionExecutor, ActionScheduler, ResourceLockManager};
use sena_core::{
    ActionId, ActionPlan, ActionRequest, ActionResult, ActionStatus, AgentId, Capability,
    ClientCommand, ClientCommandResult, ClientError, ConnectionState, MinecraftClientAdapter,
    Priority, RiskLevel, TaskId,
};
use sena_safety::{SafetyContext, SafetyGate};

// A minimal mock adapter for testing
#[derive(Debug)]
struct TestAdapter {
    state: std::sync::Mutex<ConnectionState>,
    commands: std::sync::Mutex<Vec<ClientCommand>>,
}

impl TestAdapter {
    fn new() -> Self {
        Self {
            state: std::sync::Mutex::new(ConnectionState::Ready),
            commands: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn recorded_commands(&self) -> Vec<ClientCommand> {
        self.commands.lock().unwrap().clone()
    }
}

#[async_trait::async_trait]
impl MinecraftClientAdapter for TestAdapter {
    async fn connect(
        &self,
        _config: &sena_core::ClientConfig,
    ) -> Result<sena_core::ConnectionInfo, ClientError> {
        Ok(sena_core::ConnectionInfo {
            server_address: "localhost".to_string(),
            username: "test".to_string(),
            connected_at: chrono::Utc::now(),
        })
    }

    async fn disconnect(&self) -> Result<(), ClientError> {
        Ok(())
    }

    async fn observe(&self) -> Result<sena_core::WorldObservation, ClientError> {
        Ok(sena_core::WorldObservation::empty())
    }

    async fn execute(&self, command: ClientCommand) -> Result<ClientCommandResult, ClientError> {
        self.commands.lock().unwrap().push(command.clone());
        Ok(ClientCommandResult::success(format!("{:?}", command)))
    }

    fn connection_state(&self) -> ConnectionState {
        *self.state.lock().unwrap()
    }
}

fn make_request() -> ActionRequest {
    ActionRequest::new(AgentId::new(), Capability::Mine)
        .with_action_type("mine_block")
        .with_risk(RiskLevel::Low)
        .with_task(TaskId::new())
}

fn make_plan(action_id: ActionId) -> ActionPlan {
    let mut plan = ActionPlan::new(action_id);
    plan.steps.push(sena_core::ActionStep {
        step_id: 0,
        command: ClientCommand::Chat {
            message: "step1".to_string(),
        },
        timeout_ms: 1000,
    });
    plan
}

#[test]
fn scheduler_submits_and_returns_action_id() {
    let adapter = Arc::new(TestAdapter::new());
    let gate = Arc::new(SafetyGate::default());
    let mut scheduler = ActionScheduler::new(adapter.clone(), gate.clone());

    let request = make_request();
    let action_id = request.action_id;
    let plan = make_plan(action_id);
    let returned_id = scheduler.submit(request, plan).unwrap();

    assert_eq!(returned_id, action_id);
}

#[test]
fn scheduler_tracks_submitted_actions() {
    let adapter = Arc::new(TestAdapter::new());
    let gate = Arc::new(SafetyGate::default());
    let mut scheduler = ActionScheduler::new(adapter.clone(), gate.clone());

    let request = make_request();
    let action_id = request.action_id;
    let plan = make_plan(action_id);
    scheduler.submit(request, plan).unwrap();

    let pending = scheduler.pending_actions();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0], action_id);
}

#[test]
fn scheduler_cancels_pending_action() {
    let adapter = Arc::new(TestAdapter::new());
    let gate = Arc::new(SafetyGate::default());
    let mut scheduler = ActionScheduler::new(adapter.clone(), gate.clone());

    let request = make_request();
    let action_id = request.action_id;
    let plan = make_plan(action_id);
    scheduler.submit(request, plan).unwrap();

    scheduler.cancel(action_id).unwrap();
    let pending = scheduler.pending_actions();
    assert!(pending.is_empty());
}

#[test]
fn resource_lock_manager_detects_conflicts() {
    let manager = ResourceLockManager::new();
    let action1 = ActionId::new();
    let action2 = ActionId::new();
    let resource = sena_core::ResourceKind::MovementControl;

    // First action acquires exclusive lock
    assert!(manager
        .acquire(action1, resource, sena_core::LockMode::Exclusive)
        .is_ok());

    // Second action trying to acquire same resource exclusively should fail
    assert!(manager
        .acquire(action2, resource, sena_core::LockMode::Exclusive)
        .is_err());

    // But shared lock on different action should work for different resources
    let resource2 = sena_core::ResourceKind::InventoryMutation;
    assert!(manager
        .acquire(action2, resource2, sena_core::LockMode::Exclusive)
        .is_ok());
}

#[test]
fn resource_lock_manager_releases_locks() {
    let manager = ResourceLockManager::new();
    let action = ActionId::new();
    let resource = sena_core::ResourceKind::MovementControl;

    assert!(manager
        .acquire(action, resource, sena_core::LockMode::Exclusive)
        .is_ok());
    manager.release(action, resource);
    assert!(manager
        .acquire(action, resource, sena_core::LockMode::Exclusive)
        .is_ok());
}

#[tokio::test]
async fn executor_runs_allowed_action() {
    let adapter = Arc::new(TestAdapter::new());
    let gate = Arc::new(SafetyGate::default());
    let executor = ActionExecutor::new(adapter.clone(), gate.clone());

    let request = make_request();
    let plan = make_plan(request.action_id);

    let result = executor.execute(&plan).await.unwrap();
    assert_eq!(result.status, ActionStatus::Succeeded);
    assert!(adapter.recorded_commands().len() > 0);
}

#[tokio::test]
async fn executor_rejects_high_risk_without_approval() {
    let adapter = Arc::new(TestAdapter::new());
    let gate = Arc::new(SafetyGate::default());
    let executor = ActionExecutor::new(adapter.clone(), gate.clone());

    let request = make_request();
    let mut plan = make_plan(request.action_id);
    plan.risk_estimate = RiskLevel::High;

    let result = executor.execute(&plan).await.unwrap();
    assert_eq!(result.status, ActionStatus::Rejected);
    assert!(result.error_code.is_some());
}
