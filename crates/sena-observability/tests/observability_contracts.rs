//! Contract tests for tracing context, redaction, and initialization.

use sena_config::ObservabilityConfig;
use sena_core::{ActionId, AgentId, TaskId};
use sena_observability::{
    init_observability, redact_fields, ActionTrace, ComponentLogger, DecisionTrace, TraceContext,
};

#[test]
fn root_traces_have_distinct_ids() {
    let first = TraceContext::new_root();
    let second = TraceContext::new_root();
    assert_ne!(first.trace_id, second.trace_id);
    assert_ne!(first.span_id, second.span_id);
}

#[test]
fn child_spans_share_the_trace() {
    let root = TraceContext::new_root();
    let child = root.child();
    assert_eq!(root.trace_id, child.trace_id);
    assert_ne!(root.span_id, child.span_id);
}

#[test]
fn secret_fields_are_redacted() {
    let fields = redact_fields(&[
        ("username", "Builder"),
        ("auth_token", "super-secret"),
        ("password", "hunter2"),
        ("api_key", "sk-live-123"),
    ]);

    let rendered = format!("{fields:?}");
    assert!(rendered.contains("Builder"));
    assert!(!rendered.contains("super-secret"));
    assert!(!rendered.contains("hunter2"));
    assert!(!rendered.contains("sk-live-123"));
}

#[test]
fn decision_and_action_traces_record_their_context() {
    let trace = TraceContext::new_root();
    let agent = AgentId::new();
    let task = TaskId::new();
    let action = ActionId::new();

    let decision = DecisionTrace::new(&trace, agent, Some(task), "mine_wood", 0.9);
    assert_eq!(decision.trace_id, trace.trace_id);
    assert_eq!(decision.agent_id, agent);
    assert_eq!(decision.task_id, Some(task));
    assert_eq!(decision.choice, "mine_wood");

    let action_trace = ActionTrace::new(&trace, action);
    assert_eq!(action_trace.action_id, action);
    assert_eq!(action_trace.trace_id, trace.trace_id);
}

#[test]
fn logger_exposes_its_component() {
    let logger = ComponentLogger::new("sena-test");
    assert_eq!(logger.component(), "sena-test");
    logger.info("started", &[("agent", "one")]);
}

#[test]
fn initialization_is_idempotent() {
    let config = ObservabilityConfig {
        level: "debug".to_string(),
        json: false,
    };
    assert!(init_observability(&config).is_ok());
    assert!(init_observability(&config).is_ok());
}
