//! Contract tests for action lifecycle and the client adapter boundary.

use sena_core::{
    ActionId, ActionPlan, ActionRequest, ActionStatus, AgentId, Capability, ClientCommand,
    ConnectionState, TraceId, WorldObservation, WorldPosition,
};

#[test]
fn terminal_states_never_return_to_running() {
    for status in [
        ActionStatus::Succeeded,
        ActionStatus::Failed,
        ActionStatus::Cancelled,
        ActionStatus::TimedOut,
        ActionStatus::Rejected,
        ActionStatus::Interrupted,
    ] {
        assert!(status.is_terminal());
        assert!(!status.can_transition_to(ActionStatus::Running));
    }
}

#[test]
fn happy_path_transitions_are_allowed() {
    assert!(ActionStatus::Created.can_transition_to(ActionStatus::Validating));
    assert!(ActionStatus::Validating.can_transition_to(ActionStatus::Ready));
    assert!(ActionStatus::Ready.can_transition_to(ActionStatus::Running));
    assert!(ActionStatus::Running.can_transition_to(ActionStatus::Succeeded));
}

#[test]
fn invalid_transitions_are_rejected() {
    assert!(!ActionStatus::Created.can_transition_to(ActionStatus::Running));
    assert!(!ActionStatus::Ready.can_transition_to(ActionStatus::Validating));
    assert!(!ActionStatus::Running.can_transition_to(ActionStatus::Ready));
}

#[test]
fn requests_and_plans_are_constructible_with_safe_defaults() {
    let agent = AgentId::new();
    let request = ActionRequest::new(agent, Capability::Move).with_action_type("move_to");
    assert_eq!(request.agent_id, agent);
    assert_eq!(request.action_type, "move_to");
    assert!(request.task_id.is_none());

    let plan = ActionPlan::new(request.action_id);
    assert_eq!(plan.action_id, request.action_id);
    assert!(plan.steps.is_empty());
    assert!(plan.required_capabilities.is_empty());
}

#[test]
fn commands_roundtrip_through_json() {
    let command = ClientCommand::MoveTo {
        target: WorldPosition::new(1.5, 64.0, -3.0),
    };
    let encoded = serde_json::to_string(&command).unwrap();
    let decoded: ClientCommand = serde_json::from_str(&encoded).unwrap();
    assert_eq!(command, decoded);
}

#[test]
fn observations_start_stale_until_refreshed() {
    let observation = WorldObservation::empty();
    assert!(observation.stale);
    assert_eq!(observation.sequence, 0);
    assert_eq!(observation.health, 20.0);
}

#[test]
fn only_ready_state_is_ready() {
    assert!(ConnectionState::Ready.is_ready());
    assert!(!ConnectionState::Connecting.is_ready());
    assert!(!ConnectionState::Failed.is_ready());
}

#[test]
fn results_carry_a_trace_id() {
    let result =
        sena_core::ActionResult::new(ActionId::new(), ActionStatus::Succeeded, TraceId::new());
    assert_eq!(result.status, ActionStatus::Succeeded);
    assert!(!result.trace_id.to_string().is_empty());
}
