//! Action lifecycle contracts.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::capability::Capability;
use crate::client::ClientCommand;
use crate::identity::{ActionId, AgentId, ModuleId, TaskId, TraceId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionStatus {
    Created,
    Validating,
    Ready,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    TimedOut,
    Rejected,
    Deferred,
    Interrupted,
}

impl ActionStatus {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Succeeded
                | Self::Failed
                | Self::Cancelled
                | Self::TimedOut
                | Self::Rejected
                | Self::Interrupted
        )
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        if self.is_terminal() {
            return false;
        }

        matches!(
            (self, next),
            (
                Self::Created,
                Self::Validating | Self::Rejected | Self::Cancelled
            ) | (
                Self::Validating,
                Self::Ready | Self::Rejected | Self::Failed | Self::Cancelled
            ) | (
                Self::Ready,
                Self::Running | Self::Deferred | Self::Cancelled
            ) | (Self::Deferred, Self::Ready | Self::Cancelled)
                | (
                    Self::Running,
                    Self::Succeeded
                        | Self::Failed
                        | Self::Cancelled
                        | Self::TimedOut
                        | Self::Interrupted
                )
        )
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Emergency,
    Critical,
    High,
    #[default]
    Normal,
    Low,
    Background,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    #[default]
    Safe,
    Low,
    Moderate,
    High,
    Critical,
}

/// Decision returned by the policy engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyDecision {
    Allow,
    Reject { reason: String },
    RequireApproval { reason: String },
}

/// Decision returned by the mandatory safety gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SafetyDecision {
    /// The action is allowed to proceed.
    Allow,
    /// The action is rejected and must not execute.
    Reject { reason: String },
    /// The action requires human operator approval.
    RequireApproval { reason: String },
    /// The action is deferred and may be retried later.
    Defer { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailurePolicy {
    Abort,
    Retry { max_attempts: u32 },
    Continue,
}

impl Default for FailurePolicy {
    fn default() -> Self {
        Self::Abort
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKind {
    MovementControl,
    RotationControl,
    InventoryMutation,
    MainHand,
    OffHand,
    ContainerAccess,
    ChatChannel,
    TaskOwnership,
    ClientConnection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LockMode {
    Shared,
    Exclusive,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceClaim {
    pub resource: ResourceKind,
    pub mode: LockMode,
}

impl ResourceClaim {
    pub fn exclusive(resource: ResourceKind) -> Self {
        Self {
            resource,
            mode: LockMode::Exclusive,
        }
    }

    pub fn shared(resource: ResourceKind) -> Self {
        Self {
            resource,
            mode: LockMode::Shared,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestedBy {
    DecisionEngine,
    BehaviorTree,
    Module(ModuleId),
    Hive,
    Operator,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionRequest {
    pub action_id: ActionId,
    pub agent_id: AgentId,
    pub task_id: Option<TaskId>,
    pub module_id: Option<ModuleId>,
    pub capability: Capability,
    pub action_type: String,
    pub parameters: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub deadline: Option<DateTime<Utc>>,
    pub priority: Priority,
    pub risk: RiskLevel,
    pub cancellation_token: Option<Uuid>,
    pub requested_by: RequestedBy,
    pub context_version: u64,
}

impl ActionRequest {
    pub fn new(agent_id: AgentId, capability: Capability) -> Self {
        Self {
            action_id: ActionId::new(),
            agent_id,
            task_id: None,
            module_id: None,
            capability,
            action_type: String::new(),
            parameters: serde_json::Value::Null,
            created_at: Utc::now(),
            deadline: None,
            priority: Priority::Normal,
            risk: RiskLevel::Safe,
            cancellation_token: None,
            requested_by: RequestedBy::DecisionEngine,
            context_version: 0,
        }
    }

    pub fn with_action_type(mut self, action_type: impl Into<String>) -> Self {
        self.action_type = action_type.into();
        self
    }

    pub fn with_priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_risk(mut self, risk: RiskLevel) -> Self {
        self.risk = risk;
        self
    }

    pub fn with_deadline(mut self, deadline: DateTime<Utc>) -> Self {
        self.deadline = Some(deadline);
        self
    }

    pub fn with_cancellation_token(mut self, token: Uuid) -> Self {
        self.cancellation_token = Some(token);
        self
    }

    pub fn with_task(mut self, task_id: TaskId) -> Self {
        self.task_id = Some(task_id);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionStep {
    pub step_id: u32,
    pub command: ClientCommand,
    pub timeout_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionPlan {
    pub plan_id: Uuid,
    pub action_id: ActionId,
    pub steps: Vec<ActionStep>,
    pub preconditions: Vec<String>,
    pub required_capabilities: Vec<Capability>,
    pub resource_claims: Vec<ResourceClaim>,
    pub expected_outcome: String,
    pub risk_estimate: RiskLevel,
    pub timeout_ms: u64,
    pub failure_policy: FailurePolicy,
}

impl ActionPlan {
    pub fn new(action_id: ActionId) -> Self {
        Self {
            plan_id: Uuid::now_v7(),
            action_id,
            steps: Vec::new(),
            preconditions: Vec::new(),
            required_capabilities: Vec::new(),
            resource_claims: Vec::new(),
            expected_outcome: String::new(),
            risk_estimate: RiskLevel::Safe,
            timeout_ms: 30_000,
            failure_policy: FailurePolicy::Abort,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    pub kind: String,
    pub description: String,
    pub data: serde_json::Value,
}

impl Evidence {
    pub fn new(kind: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            description: description.into(),
            data: serde_json::Value::Null,
        }
    }

    pub fn with_data(mut self, data: serde_json::Value) -> Self {
        self.data = data;
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceDelta(pub BTreeMap<String, i64>);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionResult {
    pub action_id: ActionId,
    pub status: ActionStatus,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub observed_outcome: Option<serde_json::Value>,
    pub error_code: Option<String>,
    pub retryable: bool,
    pub resource_delta: ResourceDelta,
    pub evidence: Vec<Evidence>,
    pub trace_id: TraceId,
}

impl ActionResult {
    pub fn new(action_id: ActionId, status: ActionStatus, trace_id: TraceId) -> Self {
        Self {
            action_id,
            status,
            started_at: None,
            completed_at: None,
            observed_outcome: None,
            error_code: None,
            retryable: false,
            resource_delta: ResourceDelta::default(),
            evidence: Vec::new(),
            trace_id,
        }
    }

    pub fn with_evidence(mut self, evidence: Evidence) -> Self {
        self.evidence.push(evidence);
        self
    }
}

/// Context passed to the safety gate for evaluating an action.
/// Contains runtime information such as operator approval consent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SafetyContext {
    /// Whether a human operator has consented to this action.
    pub approval_consent: bool,
    /// Optional trace ID for audit logging.
    pub trace_id: Option<TraceId>,
}
