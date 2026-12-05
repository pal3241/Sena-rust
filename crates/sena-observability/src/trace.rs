//! Trace context shared by decisions and actions.

use chrono::{DateTime, Utc};
use sena_core::{ActionId, AgentId, TaskId, TraceId};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraceContext {
    pub trace_id: TraceId,
    pub span_id: Uuid,
}

impl TraceContext {
    pub fn new_root() -> Self {
        Self {
            trace_id: TraceId::new(),
            span_id: Uuid::now_v7(),
        }
    }

    pub fn child(&self) -> Self {
        Self {
            trace_id: self.trace_id,
            span_id: Uuid::now_v7(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionTrace {
    pub trace_id: TraceId,
    pub span_id: Uuid,
    pub agent_id: AgentId,
    pub task_id: Option<TaskId>,
    pub choice: String,
    pub confidence: f32,
    pub created_at: DateTime<Utc>,
}

impl DecisionTrace {
    pub fn new(
        context: &TraceContext,
        agent_id: AgentId,
        task_id: Option<TaskId>,
        choice: impl Into<String>,
        confidence: f32,
    ) -> Self {
        Self {
            trace_id: context.trace_id,
            span_id: context.span_id,
            agent_id,
            task_id,
            choice: choice.into(),
            confidence,
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionTrace {
    pub trace_id: TraceId,
    pub span_id: Uuid,
    pub action_id: ActionId,
    pub created_at: DateTime<Utc>,
}

impl ActionTrace {
    pub fn new(context: &TraceContext, action_id: ActionId) -> Self {
        Self {
            trace_id: context.trace_id,
            span_id: context.span_id,
            action_id,
            created_at: Utc::now(),
        }
    }
}
