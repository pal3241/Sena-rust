//! Contract tests for the policy engine and safety gate.

use sena_core::{
    ActionPlan, ActionRequest, AgentId, Capability, RiskLevel, SafetyContext, SafetyDecision,
};
use sena_policy::{PolicyDecision, PolicyEngine};
use sena_safety::SafetyGate;

fn minimal_request() -> ActionRequest {
    ActionRequest::new(AgentId::new(), Capability::Mine)
        .with_action_type("mine_block")
        .with_risk(RiskLevel::Low)
}

#[test]
fn reject_on_missing_capability() {
    let engine = PolicyEngine::default();
    let mut request = minimal_request();
    request.capability = Capability::Custom("nonexistent".to_string());
    let decision = engine.evaluate(&request, &ActionPlan::new(request.action_id));
    assert!(matches!(decision, PolicyDecision::Reject { .. }));
}

#[test]
fn reject_on_policy_deny() {
    let engine = PolicyEngine::default();
    let mut request = minimal_request();
    request.capability = Capability::Custom("destroy_world".to_string());
    let decision = engine.evaluate(&request, &ActionPlan::new(request.action_id));
    assert!(matches!(decision, PolicyDecision::Reject { .. }));
}

#[test]
fn require_approval_on_high_risk() {
    let engine = PolicyEngine::default();
    let mut request = minimal_request();
    request.risk = RiskLevel::High;
    let decision = engine.evaluate(&request, &ActionPlan::new(request.action_id));
    assert!(matches!(decision, PolicyDecision::RequireApproval { .. }));
}

#[test]
fn allow_on_safe_action() {
    let engine = PolicyEngine::default();
    let request = minimal_request();
    let decision = engine.evaluate(&request, &ActionPlan::new(request.action_id));
    assert!(matches!(decision, PolicyDecision::Allow));
}

#[test]
fn safety_gate_passes_allowed_policy() {
    let gate = SafetyGate::default();
    let request = minimal_request();
    let plan = ActionPlan::new(request.action_id);
    let context = SafetyContext::default();
    let decision = gate.evaluate(&request, &plan, &context);
    assert!(matches!(decision, SafetyDecision::Allow));
}

#[test]
fn safety_gate_rejects_policy_reject() {
    let gate = SafetyGate::default();
    let mut request = minimal_request();
    request.capability = Capability::Custom("destroy_world".to_string());
    let plan = ActionPlan::new(request.action_id);
    let context = SafetyContext::default();
    let decision = gate.evaluate(&request, &plan, &context);
    assert!(matches!(decision, SafetyDecision::Reject { .. }));
}

#[test]
fn safety_gate_defer_on_approval_needed_without_consent() {
    let gate = SafetyGate::default();
    let mut request = minimal_request();
    request.risk = RiskLevel::High;
    let plan = ActionPlan::new(request.action_id);
    let context = SafetyContext::default();
    let decision = gate.evaluate(&request, &plan, &context);
    assert!(matches!(decision, SafetyDecision::RequireApproval { .. }));
}

#[test]
fn safety_gate_approves_on_high_risk_with_consent() {
    let gate = SafetyGate::default();
    let mut request = minimal_request();
    request.risk = RiskLevel::High;
    let plan = ActionPlan::new(request.action_id);
    let context = SafetyContext {
        approval_consent: true,
        ..Default::default()
    };
    let decision = gate.evaluate(&request, &plan, &context);
    assert!(matches!(decision, SafetyDecision::Allow));
}
