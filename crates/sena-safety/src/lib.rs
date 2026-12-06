//! Safety gate: the mandatory, unbypassable check that wraps the policy engine.

use std::sync::Arc;

use sena_core::{ActionPlan, ActionRequest, RiskLevel};
use sena_policy::{PolicyDecision, PolicyEngine};

pub use sena_core::SafetyContext;
pub use sena_core::SafetyDecision;

/// Safety gate that evaluates every action before execution.
///
/// The gate is mandatory: it must be called before any real action runs.
/// There is no way to bypass it.
pub struct SafetyGate {
    policy: Arc<PolicyEngine>,
}

impl SafetyGate {
    pub fn new(policy: Arc<PolicyEngine>) -> Self {
        Self { policy }
    }

    /// Evaluate an action request against policy and context.
    ///
    /// Returns a `SafetyDecision` that must be respected:
    /// - `Allow` — proceed with the action.
    /// - `Reject { reason }` — the action is refused; do not execute.
    /// - `Defer { reason }` — the action cannot proceed now (e.g. approval needed).
    /// - `RequireApproval { reason }` — escalation to a human operator is required.
    pub fn evaluate(
        &self,
        request: &ActionRequest,
        plan: &ActionPlan,
        context: &SafetyContext,
    ) -> SafetyDecision {
        let policy_decision = self.policy.evaluate(request, plan);

        match policy_decision {
            PolicyDecision::Allow => SafetyDecision::Allow,
            PolicyDecision::Reject { reason } => SafetyDecision::Reject { reason },
            PolicyDecision::RequireApproval { reason } => {
                if context.approval_consent {
                    SafetyDecision::Allow
                } else {
                    SafetyDecision::RequireApproval { reason }
                }
            }
        }
    }
}

impl Default for SafetyGate {
    fn default() -> Self {
        Self::new(Arc::new(PolicyEngine::default()))
    }
}
