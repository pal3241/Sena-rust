//! Policy engine for evaluating rules.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use crate::rules::{PolicyRule, PolicyAction, PolicyType, PolicyCondition};

/// Policy engine for evaluating policies.
pub struct PolicyEngine {
    policies: Arc<RwLock<HashMap<String, Policy>>>,
    rule_cache: Arc<RwLock<HashMap<String, Vec<PolicyRule>>>>,
}

/// Policy definition.
#[derive(Debug, Clone)]
pub struct Policy {
    pub policy_id: String,
    pub policy_type: PolicyType,
    pub name: String,
    pub description: String,
    pub rules: Vec<PolicyRule>,
    pub priority: i32,
    pub enabled: bool,
    pub version: u32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl PolicyEngine {
    pub fn new() -> Self {
        Self {
            policies: Arc::new(RwLock::new(HashMap::new())),
            rule_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a policy.
    pub fn register_policy(&self, policy: Policy) {
        let mut policies = self.policies.write();
        let policy_id = policy.policy_id.clone();
        let rules = policy.rules.clone();
        policies.insert(policy_id.clone(), policy);
        self.rule_cache.write().insert(policy_id, rules);
    }

    /// Unregister a policy.
    pub fn unregister_policy(&self, policy_id: &str) {
        self.policies.write().remove(policy_id);
        self.rule_cache.write().remove(policy_id);
    }

    /// Evaluate all policies for an action.
    pub async fn evaluate(&self, context: &PolicyContext) -> PolicyDecision {
        let policies = self.policies.read();
        let mut decisions = Vec::new();

        // Sort policies by priority (highest first)
        let mut sorted_policies: Vec<_> = policies.values().collect();
        sorted_policies.sort_by_key(|p| -p.priority);

        for policy in sorted_policies {
            if !policy.enabled {
                continue;
            }

            for rule in &policy.rules {
                if self.evaluate_condition(&rule.condition, context).await {
                    decisions.push(PolicyDecision {
                        policy_id: policy.policy_id.clone(),
                        rule_id: rule.rule_id.clone(),
                        action: rule.action.clone(),
                        priority: rule.priority,
                    });
                }
            }
        }

        // Resolve conflicts - highest priority wins
        decisions.sort_by_key(|d| -d.priority);

        if let Some(decision) = decisions.first() {
            decision.clone()
        } else {
            PolicyDecision::default()
        }
    }

    /// Evaluate a condition.
    async fn evaluate_condition(&self, condition: &PolicyCondition, context: &PolicyContext) -> bool {
        match condition {
            PolicyCondition::Always => true,
            PolicyCondition::Never => false,
            PolicyCondition::HealthBelow(threshold) => context.agent_state.health / context.agent_state.max_health < *threshold,
            PolicyCondition::HungerBelow(threshold) => context.agent_state.hunger / context.agent_state.max_hunger < *threshold,
            PolicyCondition::InCombat => context.agent_state.threat_level >= sena_core::state::ThreatLevel::Moderate,
            PolicyCondition::HasCapability(cap) => context.agent_state.capabilities.has(cap),
            PolicyCondition::InGroup(group_id) => context.agent_state.group_memberships.contains(group_id),
            PolicyCondition::TaskActive(task_id) => context.agent_state.current_task == Some(*task_id),
            PolicyCondition::Custom(expr) => {
                // In real implementation, evaluate expression
                false
            }
        }
    }

    /// Get policy by ID.
    pub fn get_policy(&self, policy_id: &str) -> Option<Policy> {
        self.policies.read().get(policy_id).cloned()
    }

    /// List all policies.
    pub fn list_policies(&self) -> Vec<Policy> {
        self.policies.read().values().cloned().collect()
    }
}

/// Policy evaluation context.
#[derive(Debug, Clone)]
pub struct PolicyContext {
    pub agent_id: AgentId,
    pub agent_state: AgentLocalState,
    pub action_type: String,
    pub action_target: Option<String>,
    pub action_parameters: serde_json::Value,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Policy decision result.
#[derive(Debug, Clone, Default)]
pub struct PolicyDecision {
    pub policy_id: String,
    pub rule_id: String,
    pub action: PolicyAction,
    pub priority: i32,
}

impl PolicyDecision {
    pub fn is_allowed(&self) -> bool {
        matches!(self.action, PolicyAction::Allow | PolicyAction::Modify(_))
    }

    pub fn is_denied(&self) -> bool {
        matches!(self.action, PolicyAction::Deny)
    }

    pub fn requires_approval(&self) -> bool {
        matches!(self.action, PolicyAction::RequireApproval)
    }

    pub fn is_deferred(&self) -> bool {
        matches!(self.action, PolicyAction::Defer)
    }
}

impl Default for PolicyEngine {
    fn default() -> Self {
        Self::new()
    }
}