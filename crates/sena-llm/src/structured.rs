//! Structured plan representation.

use serde::{Deserialize, Serialize};
use sena_core::identity::{TaskId, Priority};

/// Structured plan from LLM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredPlan {
    pub goal: String,
    pub steps: Vec<PlanStep>,
    pub conditions: PlanConditions,
    pub raw_response: Option<String>,
}

/// Plan step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanStep {
    pub action: String,
    pub parameters: serde_json::Value,
    pub preconditions: Vec<String>,
    pub expected_outcome: String,
    pub priority: Option<Priority>,
    pub timeout_secs: Option<u64>,
}

/// Plan conditions.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlanConditions {
    pub minimum_health: f32,
    pub minimum_hunger: f32,
    pub required_items: Vec<String>,
    pub required_capabilities: Vec<String>,
    pub max_risk_level: String,
}

/// Plan execution status.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanExecution {
    pub plan: StructuredPlan,
    pub current_step: usize,
    pub status: PlanStatus,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub completed_steps: Vec<StepResult>,
}

/// Plan status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanStatus {
    Pending,
    Executing,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

/// Step execution result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    pub step_index: usize,
    pub action: String,
    pub success: bool,
    pub result: serde_json::Value,
    pub error: Option<String>,
    pub duration_ms: u64,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: chrono::DateTime<chrono::Utc>,
}