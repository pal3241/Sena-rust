//! Integration test for the minimal agent vertical slice.

use std::sync::Arc;

use sena_actions::{ActionExecutor, ActionScheduler};
use sena_agent::AgentRuntime;
use sena_client::MockClientAdapter;
use sena_core::{
    ActionId, ActionPlan, ActionRequest, ActionResult, ActionStatus, AgentId, Capability,
    ClientCommand, ClientConfig, MinecraftClientAdapter, RiskLevel, TaskId, TraceId,
};
use sena_safety::SafetyGate;

#[tokio::test]
async fn vertical_slice_mock_client_connect_observe_plan_execute() {
    // Setup: mock client, safety gate, executor, runtime
    let mock_client = Arc::new(MockClientAdapter::new());
    let gate = Arc::new(SafetyGate::default());
    let executor = ActionExecutor::new(mock_client.clone(), gate.clone());

    // Connect
    let config = ClientConfig::default();
    let info = mock_client.connect(&config).await.unwrap();
    assert_eq!(info.username, "SenaBot");
    assert!(mock_client.connection_state().is_ready());

    // Observe (empty observation since it's a mock)
    let obs = mock_client.observe().await.unwrap();
    assert_eq!(obs.sequence, 1);

    // Create a move action request
    let request = ActionRequest::new(AgentId::new(), Capability::Move)
        .with_action_type("move_to")
        .with_risk(RiskLevel::Low)
        .with_task(TaskId::new());

    // Plan the action
    let mut plan = ActionPlan::new(request.action_id);
    plan.steps.push(sena_core::ActionStep {
        step_id: 0,
        command: ClientCommand::MoveTo {
            target: sena_core::WorldPosition::new(100.0, 64.0, 100.0),
        },
        timeout_ms: 5000,
    });
    plan.risk_estimate = RiskLevel::Low;

    // Execute via the executor (bypassing the full runtime for this test)
    let result = executor.execute(&plan).await.unwrap();

    // Assert: action succeeded and mock recorded the MoveTo command
    assert_eq!(result.status, ActionStatus::Succeeded);
    let recorded = mock_client.recorded_commands();
    assert_eq!(recorded.len(), 1);
    assert!(matches!(recorded[0], ClientCommand::MoveTo { .. }));

    // Verify the target position
    if let ClientCommand::MoveTo { target } = &recorded[0] {
        assert_eq!(target.x, 100.0);
        assert_eq!(target.y, 64.0);
        assert_eq!(target.z, 100.0);
    }
}

#[tokio::test]
async fn vertical_slice_full_runtime_tick() {
    let mock_client = Arc::new(MockClientAdapter::new());
    let gate = Arc::new(SafetyGate::default());
    let scheduler = Arc::new(ActionScheduler::new(mock_client.clone(), gate.clone()));
    let executor = Arc::new(ActionExecutor::new(mock_client.clone(), gate.clone()));

    let config = ClientConfig::default();
    mock_client.connect(&config).await.unwrap();

    let mut runtime = AgentRuntime::new(
        config,
        mock_client.clone(),
        scheduler.clone(),
        executor.clone(),
    );

    // Run one tick - should not panic
    let tick_result = runtime.tick().await;
    assert!(tick_result.is_ok());

    // Runtime should be running
    assert!(runtime.is_running());
}
