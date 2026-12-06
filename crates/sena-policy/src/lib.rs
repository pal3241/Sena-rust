//! Policy engine: evaluates whether an action request complies with policy.

use sena_core::{ActionPlan, ActionRequest, Capability, RiskLevel};
use serde::{Deserialize, Serialize};

/// Default policy engine with a minimal allow-list.
#[derive(Debug, Clone)]
pub struct PolicyEngine {
    allowed_capabilities: Vec<Capability>,
    denied_capabilities: Vec<Capability>,
}

/// Decision returned by the policy engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyDecision {
    Allow,
    Reject { reason: String },
    RequireApproval { reason: String },
}

impl PolicyEngine {
    /// Create a policy engine with custom allow/deny lists.
    pub fn new(allowed: &[Capability], denied: &[Capability]) -> Self {
        Self {
            allowed_capabilities: allowed.to_vec(),
            denied_capabilities: denied.to_vec(),
        }
    }

    fn capability_to_str(cap: &Capability) -> String {
        match cap {
            Capability::Move => "move".to_string(),
            Capability::Navigate => "navigate".to_string(),
            Capability::Mine => "mine".to_string(),
            Capability::Place => "place".to_string(),
            Capability::Craft => "craft".to_string(),
            Capability::Attack => "attack".to_string(),
            Capability::Defend => "defend".to_string(),
            Capability::Eat => "eat".to_string(),
            Capability::Inventory => "inventory".to_string(),
            Capability::Container => "container".to_string(),
            Capability::Chat => "chat".to_string(),
            Capability::Scout => "scout".to_string(),
            Capability::Build => "build".to_string(),
            Capability::Rescue => "rescue".to_string(),
            Capability::Lead => "lead".to_string(),
            Capability::Follow => "follow".to_string(),
            Capability::Trade => "trade".to_string(),
            Capability::Custom(s) => s.clone(),
        }
    }

    pub fn evaluate(&self, request: &ActionRequest, _plan: &ActionPlan) -> PolicyDecision {
        let cap_str = Self::capability_to_str(&request.capability);

        // Explicit deny takes priority.
        if self
            .denied_capabilities
            .iter()
            .any(|denied| Self::capability_to_str(denied) == cap_str)
        {
            return PolicyDecision::Reject {
                reason: format!("capability '{}' is denied by policy", cap_str),
            };
        }

        // High-risk actions always require approval.
        if matches!(request.risk, RiskLevel::High | RiskLevel::Critical) {
            return PolicyDecision::RequireApproval {
                reason: format!("action '{}' has risk level {:?}", cap_str, request.risk),
            };
        }

        // Unknown capabilities are rejected (fail closed).
        if !self
            .allowed_capabilities
            .iter()
            .any(|allowed| Self::capability_to_str(allowed) == cap_str)
        {
            return PolicyDecision::Reject {
                reason: format!("capability '{}' is not allowed by policy", cap_str),
            };
        }

        PolicyDecision::Allow
    }
}

impl Default for PolicyEngine {
    fn default() -> Self {
        Self::new(
            &[
                Capability::Mine,
                Capability::Move,
                Capability::Chat,
                Capability::Attack,
                Capability::Container,
                Capability::Craft,
                Capability::Place,
                Capability::Inventory,
            ],
            &[Capability::Custom("destroy_world".to_string())],
        )
    }
}
