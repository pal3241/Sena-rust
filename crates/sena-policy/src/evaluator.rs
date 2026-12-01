//! Policy evaluator for complex evaluations.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use crate::engine::{PolicyEngine, PolicyContext, PolicyDecision};
use crate::rules::{PolicyRule, PolicyAction, PolicyCondition};

/// Policy evaluator with advanced features.
pub struct PolicyEvaluator {
    engine: PolicyEngine,
    decision_cache: Arc<RwLock<HashMap<String, CachedDecision>>>,
    audit_log: Arc<RwLock<Vec<AuditEntry>>>,
}

/// Cached policy decision.
#[derive(Debug, Clone)]
struct CachedDecision {
    decision: PolicyDecision,
    context_hash: u64,
    cached_at: chrono::DateTime<chrono::Utc>,
    ttl: std::time::Duration,
}

/// Audit log entry.
#[derive(Debug, Clone)]
pub struct AuditEntry {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub agent_id: AgentId,
    pub action_type: String,
    pub decision: PolicyDecision,
    pub context: serde_json::Value,
}

impl PolicyEvaluator {
    pub fn new(engine: PolicyEngine) -> Self {
        Self {
            engine,
            decision_cache: Arc::new(RwLock::new(HashMap::new())),
            audit_log: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Evaluate policy with caching.
    pub async fn evaluate(&self, context: &PolicyContext) -> PolicyDecision {
        // Generate cache key
        let cache_key = self.generate_cache_key(context);

        // Check cache
        if let Some(cached) = self.decision_cache.read().get(&cache_key) {
            if cached.cached_at + chrono::Duration::from_std(cached.ttl).unwrap_or_default() > chrono::Utc::now() {
                return cached.decision.clone();
            }
        }

        // Evaluate
        let decision = self.engine.evaluate(context).await;

        // Cache result
        self.decision_cache.write().insert(cache_key, CachedDecision {
            decision: decision.clone(),
            context_hash: self.hash_context(context),
            cached_at: chrono::Utc::now(),
            ttl: std::time::Duration::from_secs(60),
        });

        // Log audit
        self.log_audit(context, &decision).await;

        decision
    }

    /// Evaluate with explanation.
    pub async fn evaluate_with_explanation(&self, context: &PolicyContext) -> (PolicyDecision, Vec<String>) {
        let decision = self.evaluate(context).await;
        let explanations = self.explain_decision(&decision, context).await;
        (decision, explanations)
    }

    fn generate_cache_key(&self, context: &PolicyContext) -> String {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        context.agent_id.hash(&mut hasher);
        context.action_type.hash(&mut hasher);
        context.action_target.hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }

    fn hash_context(&self, context: &PolicyContext) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        context.agent_id.hash(&mut hasher);
        context.action_type.hash(&mut hasher);
        context.action_target.hash(&mut hasher);
        hasher.finish()
    }

    async fn explain_decision(&self, decision: &PolicyDecision, context: &PolicyContext) -> Vec<String> {
        let mut explanations = Vec::new();

        if decision.policy_id.is_empty() {
            explanations.push("No matching policy found - defaulting to allow".to_string());
            return explanations;
        }

        explanations.push(format!("Policy '{}' rule '{}' matched", decision.policy_id, decision.rule_id));
        explanations.push(format!("Action: {:?}", decision.action));

        match &decision.action {
            PolicyAction::Allow => explanations.push("Action allowed".to_string()),
            PolicyAction::Deny => explanations.push("Action denied".to_string()),
            PolicyAction::RequireApproval => explanations.push("Action requires approval".to_string()),
            PolicyAction::Defer => explanations.push("Action deferred".to_string()),
            PolicyAction::Log => explanations.push("Action logged".to_string()),
            PolicyAction::Modify(mods) => explanations.push(format!("Action modified: {}", mods)),
        }

        explanations
    }

    async fn log_audit(&self, context: &PolicyContext, decision: &PolicyDecision) {
        let entry = AuditEntry {
            timestamp: chrono::Utc::now(),
            agent_id: context.agent_id,
            action_type: context.action_type.clone(),
            decision: decision.clone(),
            context: serde_json::json!({
                "target": context.action_target,
                "parameters": context.action_parameters,
            }),
        };

        let mut log = self.audit_log.write();
        log.push(entry);

        // Keep only last 10000 entries
        if log.len() > 10000 {
            log.remove(0);
        }
    }

    /// Get audit log.
    pub fn audit_log(&self, limit: usize) -> Vec<AuditEntry> {
        self.audit_log.read()
            .iter()
            .rev()
            .take(limit)
            .cloned()
            .collect()
    }

    /// Get audit log for specific agent.
    pub fn agent_audit_log(&self, agent_id: &AgentId, limit: usize) -> Vec<AuditEntry> {
        self.audit_log.read()
            .iter()
            .rev()
            .filter(|e| e.agent_id == *agent_id)
            .take(limit)
            .cloned()
            .collect()
    }

    /// Clear decision cache.
    pub fn clear_cache(&self) {
        self.decision_cache.write().clear();
    }

    /// Get engine reference.
    pub fn engine(&self) -> &PolicyEngine {
        &self.engine
    }
}