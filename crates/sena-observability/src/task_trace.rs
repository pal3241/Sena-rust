//! Task execution tracing.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use sena_core::identity::*;
use sena_core::event::WorldPosition;
use uuid::Uuid;

/// Task execution trace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskTrace {
    pub trace_id: Uuid,
    pub task_id: TaskId,
    pub agent_id: AgentId,
    pub group_id: Option<GroupId>,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub status: TaskTraceStatus,
    pub objective: String,
    pub priority: Priority,
    pub steps: Vec<TaskStep>,
    pub handoffs: Vec<HandoffRecord>,
    pub assistance: Vec<AssistanceRecord>,
    pub resources: Vec<ResourceRecord>,
    pub decisions: Vec<DecisionId>,
    pub final_result: Option<TaskFinalResult>,
}

/// Task trace status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskTraceStatus {
    Created,
    Assigned,
    InProgress,
    Paused,
    HandoffPending,
    Completed,
    Failed,
    Cancelled,
}

/// Individual task step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStep {
    pub step_id: Uuid,
    pub step_type: TaskStepType,
    pub description: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub status: TaskStepStatus,
    pub action: Option<String>,
    pub target: Option<String>,
    pub location: Option<WorldPosition>,
    pub duration_ms: Option<u64>,
    pub result: Option<TaskStepResult>,
    pub knowledge_used: Vec<KnowledgeId>,
    pub strategy_used: Option<StrategyId>,
}

/// Task step type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStepType {
    Planning,
    Navigation,
    Mining,
    Gathering,
    Crafting,
    Building,
    Combat,
    Interaction,
    Waiting,
    Communication,
    Recovery,
    Custom,
}

/// Task step status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStepStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Skipped,
    Cancelled,
}

/// Task step result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStepResult {
    pub success: bool,
    pub items_gained: HashMap<String, u32>,
    pub items_lost: HashMap<String, u32>,
    pub experience_gained: f32,
    pub health_change: f32,
    pub hunger_change: f32,
    pub damage_taken: f32,
    pub error: Option<String>,
}

/// Handoff record in task trace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffRecord {
    pub handoff_id: HandoffId,
    pub from_agent: AgentId,
    pub to_agent: AgentId,
    pub initiated_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub success: bool,
    pub reason: String,
    pub context_transferred: bool,
}

/// Assistance record in task trace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistanceRecord {
    pub help_request_id: HelpRequestId,
    pub helper: AgentId,
    pub help_type: HelpType,
    pub requested_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub success: bool,
    pub duration_ms: Option<u64>,
}

/// Help type (re-exported for convenience).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HelpType {
    CombatSupport,
    ResourceDelivery,
    InventoryTransfer,
    NavigationSupport,
    Rescue,
    Repair,
    ConstructionSupport,
    MedicalSupport,
    GeneralSupport,
}

/// Resource record in task trace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceRecord {
    pub transfer_id: TransferId,
    pub item: ItemIdentifier,
    pub amount: u32,
    pub from_agent: Option<AgentId>,
    pub to_agent: Option<AgentId>,
    pub requested_at: DateTime<Utc>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub status: TransferStatus,
}

/// Transfer status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransferStatus {
    Requested,
    Reserved,
    Accepted,
    InTransit,
    Delivered,
    Failed,
    Cancelled,
}

/// Item identifier.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemIdentifier {
    pub namespace: String,
    pub path: String,
    pub variant: Option<String>,
}

/// Task final result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskFinalResult {
    pub success: bool,
    pub completion_percentage: f32,
    pub total_duration_ms: u64,
    pub items_collected: HashMap<String, u32>,
    pub experience_gained: f32,
    pub knowledge_gained: Vec<KnowledgeId>,
    pub strategies_updated: Vec<StrategyId>,
    pub errors: Vec<String>,
    pub lessons_learned: Vec<String>,
}

/// Knowledge ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KnowledgeId(pub Uuid);

impl KnowledgeId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for KnowledgeId {
    fn default() -> Self {
        Self::new()
    }
}

/// Strategy ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StrategyId(pub Uuid);

impl StrategyId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for StrategyId {
    fn default() -> Self {
        Self::new()
    }
}

/// Task trace store.
pub struct TaskTraceStore {
    traces: RwLock<HashMap<TaskId, TaskTrace>>,
    by_agent: RwLock<HashMap<AgentId, Vec<TaskId>>>,
    by_group: RwLock<HashMap<GroupId, Vec<TaskId>>>,
    max_traces: usize,
}

impl TaskTraceStore {
    pub fn new(max_traces: usize) -> Self {
        Self {
            traces: RwLock::new(HashMap::new()),
            by_agent: RwLock::new(HashMap::new()),
            by_group: RwLock::new(HashMap::new()),
            max_traces,
        }
    }

    pub fn create(&self, trace: TaskTrace) {
        let task_id = trace.task_id;
        let agent_id = trace.agent_id;
        let group_id = trace.group_id;

        // Check capacity
        if self.traces.read().len() >= self.max_traces {
            // Remove oldest completed trace
            let oldest = self.traces.read()
                .iter()
                .filter(|(_, t)| matches!(t.status, TaskTraceStatus::Completed | TaskTraceStatus::Failed | TaskTraceStatus::Cancelled))
                .min_by_key(|(_, t)| t.created_at)
                .map(|(id, _)| *id);

            if let Some(id) = oldest {
                self.remove(&id);
            }
        }

        self.traces.write().insert(task_id, trace);
        self.by_agent.write().entry(agent_id).or_default().push(task_id);
        if let Some(group_id) = group_id {
            self.by_group.write().entry(group_id).or_default().push(task_id);
        }
    }

    pub fn update<F>(&self, task_id: &TaskId, f: F) -> bool
    where
        F: FnOnce(&mut TaskTrace),
    {
        if let Some(trace) = self.traces.write().get_mut(task_id) {
            f(trace);
            true
        } else {
            false
        }
    }

    pub fn get(&self, task_id: &TaskId) -> Option<TaskTrace> {
        self.traces.read().get(task_id).cloned()
    }

    pub fn remove(&self, task_id: &TaskId) -> Option<TaskTrace> {
        if let Some(trace) = self.traces.write().remove(task_id) {
            if let Some(list) = self.by_agent.write().get_mut(&trace.agent_id) {
                list.retain(|id| id != task_id);
            }
            if let Some(group_id) = trace.group_id {
                if let Some(list) = self.by_group.write().get_mut(&group_id) {
                    list.retain(|id| id != task_id);
                }
            }
            Some(trace)
        } else {
            None
        }
    }

    pub fn get_by_agent(&self, agent_id: &AgentId, limit: usize) -> Vec<TaskTrace> {
        self.by_agent.read()
            .get(agent_id)
            .map(|ids| {
                ids.iter()
                    .rev()
                    .take(limit)
                    .filter_map(|id| self.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn get_by_group(&self, group_id: &GroupId, limit: usize) -> Vec<TaskTrace> {
        self.by_group.read()
            .get(group_id)
            .map(|ids| {
                ids.iter()
                    .rev()
                    .take(limit)
                    .filter_map(|id| self.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn active_tasks(&self) -> Vec<TaskTrace> {
        self.traces.read()
            .values()
            .filter(|t| matches!(t.status, TaskTraceStatus::Assigned | TaskTraceStatus::InProgress | TaskTraceStatus::Paused | TaskTraceStatus::HandoffPending))
            .cloned()
            .collect()
    }

    pub fn completed_tasks(&self, limit: usize) -> Vec<TaskTrace> {
        self.traces.read()
            .values()
            .filter(|t| matches!(t.status, TaskTraceStatus::Completed | TaskTraceStatus::Failed | TaskTraceStatus::Cancelled))
            .rev()
            .take(limit)
            .cloned()
            .collect()
    }

    pub fn count(&self) -> usize {
        self.traces.read().len()
    }
}

/// Global task trace store.
static GLOBAL_TASK_STORE: once_cell::sync::Lazy<Arc<TaskTraceStore>> = once_cell::sync::Lazy::new(|| {
    Arc::new(TaskTraceStore::new(10000))
});

/// Get the global task trace store.
pub fn global_task_store() -> Arc<TaskTraceStore> {
    GLOBAL_TASK_STORE.clone()
}

/// Create a new task trace.
pub fn create_task_trace(
    task_id: TaskId,
    agent_id: AgentId,
    group_id: Option<GroupId>,
    objective: String,
    priority: Priority,
) -> TaskTrace {
    TaskTrace {
        trace_id: Uuid::new_v4(),
        task_id,
        agent_id,
        group_id,
        created_at: Utc::now(),
        started_at: None,
        completed_at: None,
        status: TaskTraceStatus::Created,
        objective,
        priority,
        steps: Vec::new(),
        handoffs: Vec::new(),
        assistance: Vec::new(),
        resources: Vec::new(),
        decisions: Vec::new(),
        final_result: None,
    }
}

/// Record a task step.
pub fn record_task_step(task_id: &TaskId, step: TaskStep) {
    global_task_store().update(task_id, |trace| {
        trace.steps.push(step);
    });
}

/// Record a handoff.
pub fn record_task_handoff(task_id: &TaskId, handoff: HandoffRecord) {
    global_task_store().update(task_id, |trace| {
        trace.handoffs.push(handoff);
    });
}

/// Record assistance.
pub fn record_task_assistance(task_id: &TaskId, assistance: AssistanceRecord) {
    global_task_store().update(task_id, |trace| {
        trace.assistance.push(assistance);
    });
}

/// Record resource transfer.
pub fn record_task_resource(task_id: &TaskId, resource: ResourceRecord) {
    global_task_store().update(task_id, |trace| {
        trace.resources.push(resource);
    });
}

/// Record decision reference.
pub fn record_task_decision(task_id: &TaskId, decision_id: DecisionId) {
    global_task_store().update(task_id, |trace| {
        trace.decisions.push(decision_id);
    });
}

/// Complete a task trace.
pub fn complete_task_trace(
    task_id: &TaskId,
    status: TaskTraceStatus,
    result: TaskFinalResult,
) {
    global_task_store().update(task_id, |trace| {
        trace.status = status;
        trace.completed_at = Some(Utc::now());
        trace.final_result = Some(result);
    });
}

/// Start a task trace (when agent begins work).
pub fn start_task_trace(task_id: &TaskId) {
    global_task_store().update(task_id, |trace| {
        trace.status = TaskTraceStatus::InProgress;
        trace.started_at = Some(Utc::now());
    });
}

/// Pause a task trace.
pub fn pause_task_trace(task_id: &TaskId) {
    global_task_store().update(task_id, |trace| {
        trace.status = TaskTraceStatus::Paused;
    });
}

/// Resume a task trace.
pub fn resume_task_trace(task_id: &TaskId) {
    global_task_store().update(task_id, |trace| {
        trace.status = TaskTraceStatus::InProgress;
    });
}

/// Get task trace statistics.
pub fn get_task_statistics() -> TaskStatistics {
    let traces = global_task_store().traces.read();
    let total = traces.len();
    let active = traces.values().filter(|t| matches!(t.status, TaskTraceStatus::Assigned | TaskTraceStatus::InProgress)).count();
    let completed = traces.values().filter(|t| t.status == TaskTraceStatus::Completed).count();
    let failed = traces.values().filter(|t| t.status == TaskTraceStatus::Failed).count();
    let cancelled = traces.values().filter(|t| t.status == TaskTraceStatus::Cancelled).count();

    let avg_duration = traces.values()
        .filter_map(|t| t.completed_at.zip(t.started_at))
        .map(|(end, start)| (end - start).num_milliseconds() as u64)
        .sum::<u64>() / completed.max(1) as u64;

    TaskStatistics {
        total,
        active,
        completed,
        failed,
        cancelled,
        avg_duration_ms: avg_duration,
    }
}

/// Task statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStatistics {
    pub total: usize,
    pub active: usize,
    pub completed: usize,
    pub failed: usize,
    pub cancelled: usize,
    pub avg_duration_ms: u64,
}