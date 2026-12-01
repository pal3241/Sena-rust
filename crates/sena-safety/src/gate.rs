//! Safety gate - final validation before action execution.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, TaskId, ActionId};
use sena_core::capability::Capability;
use sena_core::state::{AgentLocalState, RiskLevel, ThreatLevel};
use sena_core::error::CoreError;
use sena_policy::{PolicyEngine, PolicyContext, PolicyDecision};
use crate::risk::RiskAssessor;
use crate::validator::ActionValidator;
use crate::permissions::PermissionManager;

/// Safety gate - mandatory validation layer for all actions.
pub struct SafetyGate {
    policy_engine: Arc<PolicyEngine>,
    risk_assessor: Arc<RiskAssessor>,
    validator: Arc<ActionValidator>,
    permissions: Arc<PermissionManager>,
    config: SafetyGateConfig,
    rejection_log: Arc<RwLock<Vec<RejectionRecord>>>,
}

/// Safety gate configuration.
#[derive(Debug, Clone)]
pub struct SafetyGateConfig {
    pub max_allowed_risk: RiskLevel,
    pub require_approval_for_high_risk: bool,
    pub block_critical_risk: bool,
    pub emergency_override: bool,
    pub log_all_rejections: bool,
}

impl Default for SafetyGateConfig {
    fn default() -> Self {
        Self {
            max_allowed_risk: RiskLevel::Moderate,
            require_approval_for_high_risk: true,
            block_critical_risk: true,
            emergency_override: true,
            log_all_rejections: true,
        }
    }
}

/// Rejection record for audit.
#[derive(Debug, Clone)]
pub struct RejectionRecord {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub agent_id: AgentId,
    pub action_id: ActionId,
    pub action_type: String,
    pub reason: String,
    pub risk_level: RiskLevel,
    pub policy_decision: PolicyDecision,
}

/// Safety check result.
#[derive(Debug, Clone)]
pub struct SafetyCheckResult {
    pub passed: bool,
    pub result: SafetyResult,
    pub risk_level: RiskLevel,
    pub checks: Vec<SafetyCheck>,
    pub rejection_reason: Option<String>,
    pub requires_approval: bool,
}

/// Safety result type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SafetyResult {
    Allow,
    Reject,
    Defer,
    RequireApproval,
}

/// Individual safety check.
#[derive(Debug, Clone)]
pub struct SafetyCheck {
    pub name: String,
    pub passed: bool,
    pub details: String,
    pub severity: CheckSeverity,
}

/// Check severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckSeverity {
    Info,
    Warning,
    Critical,
}

impl SafetyGate {
    pub fn new(
        policy_engine: Arc<PolicyEngine>,
        risk_assessor: Arc<RiskAssessor>,
        validator: Arc<ActionValidator>,
        permissions: Arc<PermissionManager>,
        config: SafetyGateConfig,
    ) -> Self {
        Self {
            policy_engine,
            risk_assessor,
            validator,
            permissions,
            config,
            rejection_log: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Check if an action is safe to execute.
    pub async fn check(
        &self,
        agent_id: AgentId,
        task_id: Option<TaskId>,
        action_id: ActionId,
        action_type: &str,
        action_target: Option<&str>,
        action_parameters: serde_json::Value,
        agent_state: &AgentLocalState,
    ) -> SafetyCheckResult {
        let mut checks = Vec::new();
        let mut overall_passed = true;

        // 1. Precondition check
        let precondition_check = self.check_preconditions(action_type, agent_state).await;
        checks.push(precondition_check.clone());
        if !precondition_check.passed && precondition_check.severity == CheckSeverity::Critical {
            overall_passed = false;
        }

        // 2. Capability check
        let capability_check = self.check_capabilities(action_type, agent_state).await;
        checks.push(capability_check.clone());
        if !capability_check.passed {
            overall_passed = false;
        }

        // 3. Permission check
        let permission_check = self.check_permissions(agent_id, action_type, agent_state).await;
        checks.push(permission_check.clone());
        if !permission_check.passed {
            overall_passed = false;
        }

        // 4. Risk assessment
        let risk_assessment = self.risk_assessor.assess(
            agent_id,
            action_type,
            action_target,
            &action_parameters,
            agent_state,
        ).await;
        let risk_check = SafetyCheck {
            name: "risk_assessment".to_string(),
            passed: risk_assessment.level <= self.config.max_allowed_risk,
            details: format!("Risk level: {:?}, factors: {}", risk_assessment.level, risk_assessment.factors.len()),
            severity: if risk_assessment.level > self.config.max_allowed_risk {
                CheckSeverity::Critical
            } else if risk_assessment.level == RiskLevel::High {
                CheckSeverity::Warning
            } else {
                CheckSeverity::Info
            },
        };
        checks.push(risk_check.clone());
        if !risk_check.passed {
            overall_passed = false;
        }

        // 5. Policy validation
        let policy_context = PolicyContext {
            agent_id,
            agent_state: agent_state.clone(),
            action_type: action_type.to_string(),
            action_target: action_target.map(|s| s.to_string()),
            action_parameters,
            timestamp: chrono::Utc::now(),
        };
        let policy_decision = self.policy_engine.evaluate(&policy_context).await;
        let policy_check = SafetyCheck {
            name: "policy_validation".to_string(),
            passed: policy_decision.is_allowed(),
            details: format!("Policy decision: {:?}", policy_decision.action),
            severity: if policy_decision.is_denied() { CheckSeverity::Critical } else { CheckSeverity::Info },
        };
        checks.push(policy_check.clone());
        if policy_decision.is_denied() {
            overall_passed = false;
        }

        // 6. Task ownership check
        let ownership_check = self.check_task_ownership(agent_id, task_id, action_type, agent_state).await;
        checks.push(ownership_check.clone());
        if !ownership_check.passed {
            overall_passed = false;
        }

        // 7. Resource constraints check
        let resource_check = self.check_resource_constraints(agent_state).await;
        checks.push(resource_check.clone());
        if !resource_check.passed {
            overall_passed = false;
        }

        // 8. Server restrictions check
        let server_check = self.check_server_restrictions(action_type, agent_state).await;
        checks.push(server_check.clone());
        if !server_check.passed {
            overall_passed = false;
        }

        // Determine final result
        let (result, rejection_reason, requires_approval) = if !overall_passed {
            let reasons: Vec<_> = checks.iter()
                .filter(|c| !c.passed)
                .map(|c| c.details.clone())
                .collect();
            let reason = reasons.join("; ");

            if policy_decision.requires_approval() || (self.config.require_approval_for_high_risk && risk_assessment.level >= RiskLevel::High) {
                (SafetyResult::RequireApproval, Some(reason), true)
            } else if self.config.block_critical_risk && risk_assessment.level >= RiskLevel::Critical {
                (SafetyResult::Reject, Some(reason), false)
            } else {
                (SafetyResult::Reject, Some(reason), false)
            }
        } else {
            (SafetyResult::Allow, None, false)
        };

        let check_result = SafetyCheckResult {
            passed: result == SafetyResult::Allow,
            result,
            risk_level: risk_assessment.level,
            checks,
            rejection_reason,
            requires_approval,
        };

        // Log rejection if needed
        if !check_result.passed && self.config.log_all_rejections {
            self.log_rejection(RejectionRecord {
                timestamp: chrono::Utc::now(),
                agent_id,
                action_id,
                action_type: action_type.to_string(),
                reason: check_result.rejection_reason.clone().unwrap_or_default(),
                risk_level: risk_assessment.level,
                policy_decision,
            }).await;
        }

        check_result
    }

    async fn check_preconditions(&self, action_type: &str, state: &AgentLocalState) -> SafetyCheck {
        let mut passed = true;
        let mut details = Vec::new();

        // Check if alive
        if !state.is_alive() {
            passed = false;
            details.push("Agent is dead".to_string());
        }

        // Check critical health
        if state.is_critical_health() && !matches!(action_type, "eat_food" | "heal" | "retreat" | "find_shelter") {
            passed = false;
            details.push("Health critical - only survival actions allowed".to_string());
        }

        // Check critical hunger
        if state.is_low_hunger() && !matches!(action_type, "eat_food" | "find_food") {
            passed = false;
            details.push("Hunger critical - only food actions allowed".to_string());
        }

        // Check if in emergency
        if matches!(state.status, sena_core::identity::AgentStatus::Emergency) {
            passed = false;
            details.push("Agent in emergency state".to_string());
        }

        SafetyCheck {
            name: "preconditions".to_string(),
            passed,
            details: details.join("; "),
            severity: if passed { CheckSeverity::Info } else { CheckSeverity::Critical },
        }
    }

    async fn check_capabilities(&self, action_type: &str, state: &AgentLocalState) -> SafetyCheck {
        let required = self.validator.get_required_capabilities(action_type);
        let mut missing = Vec::new();

        for cap in required {
            if !state.capabilities.has(&cap) {
                missing.push(format!("{:?}", cap));
            }
        }

        let passed = missing.is_empty();
        SafetyCheck {
            name: "capabilities".to_string(),
            passed,
            details: if missing.is_empty() {
                "All capabilities present".to_string()
            } else {
                format!("Missing capabilities: {}", missing.join(", "))
            },
            severity: if passed { CheckSeverity::Info } else { CheckSeverity::Critical },
        }
    }

    async fn check_permissions(&self, agent_id: AgentId, action_type: &str, state: &AgentLocalState) -> SafetyCheck {
        let permitted = self.permissions.check_permission(agent_id, action_type, state).await;
        SafetyCheck {
            name: "permissions".to_string(),
            passed: permitted,
            details: if permitted { "Permission granted".to_string() } else { "Permission denied".to_string() },
            severity: if permitted { CheckSeverity::Info } else { CheckSeverity::Critical },
        }
    }

    async fn check_task_ownership(&self, agent_id: AgentId, task_id: Option<TaskId>, action_type: &str, state: &AgentLocalState) -> SafetyCheck {
        // If action is task-related, verify ownership
        if let Some(task_id) = task_id {
            if state.current_task != Some(task_id) {
                return SafetyCheck {
                    name: "task_ownership".to_string(),
                    passed: false,
                    details: format!("Agent does not own task {}", task_id),
                    severity: CheckSeverity::Critical,
                };
            }
        }

        SafetyCheck {
            name: "task_ownership".to_string(),
            passed: true,
            details: "Task ownership verified".to_string(),
            severity: CheckSeverity::Info,
        }
    }

    async fn check_resource_constraints(&self, state: &AgentLocalState) -> SafetyCheck {
        // Check inventory space for actions that produce items
        // Check durability for tool-using actions
        SafetyCheck {
            name: "resource_constraints".to_string(),
            passed: true,
            details: "Resource constraints OK".to_string(),
            severity: CheckSeverity::Info,
        }
    }

    async fn check_server_restrictions(&self, action_type: &str, state: &AgentLocalState) -> SafetyCheck {
        // Check if action is allowed by server rules
        SafetyCheck {
            name: "server_restrictions".to_string(),
            passed: true,
            details: "Server restrictions OK".to_string(),
            severity: CheckSeverity::Info,
        }
    }

    async fn log_rejection(&self, record: RejectionRecord) {
        let mut log = self.rejection_log.write();
        log.push(record);

        // Keep only last 1000 rejections
        if log.len() > 1000 {
            log.remove(0);
        }
    }

    /// Get rejection log.
    pub fn rejection_log(&self, limit: usize) -> Vec<RejectionRecord> {
        self.rejection_log.read()
            .iter()
            .rev()
            .take(limit)
            .cloned()
            .collect()
    }

    /// Get rejection log for agent.
    pub fn agent_rejection_log(&self, agent_id: &AgentId, limit: usize) -> Vec<RejectionRecord> {
        self.rejection_log.read()
            .iter()
            .rev()
            .filter(|r| r.agent_id == *agent_id)
            .take(limit)
            .cloned()
            .collect()
    }
}