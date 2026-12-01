//! Task manager for agent.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{TaskId, TaskOwner, Priority, WorldPosition};
use sena_core::capability::Capability;
use sena_core::state::GroupTaskState;
use sena_core::error::CoreError;
use chrono::{DateTime, Utc};

/// Task manager for handling agent tasks.
#[derive(Debug, Clone)]
pub struct TaskManager {
    tasks: Arc<RwLock<HashMap<TaskId, TaskState>>>,
    current_task: Arc<RwLock<Option<TaskId>>>,
}

/// Internal task state.
#[derive(Debug, Clone)]
struct TaskState {
    task: GroupTaskState,
    assigned_at: DateTime<Utc>,
    started_at: Option<DateTime<Utc>>,
    deadline: Option<DateTime<Utc>>,
}

impl TaskManager {
    pub fn new() -> Self {
        Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
            current_task: Arc::new(RwLock::new(None)),
        }
    }

    /// Assign a new task to the agent.
    pub async fn assign_task(
        &self,
        task_id: TaskId,
        objective: String,
        priority: Priority,
        required_capabilities: Vec<Capability>,
        location: Option<WorldPosition>,
        deadline: Option<DateTime<Utc>>,
    ) -> Result<(), CoreError> {
        let mut tasks = self.tasks.write();
        let mut current = self.current_task.write();

        // If there's a current task, check if we can preempt
        if let Some(current_id) = *current {
            if let Some(current_task) = tasks.get(&current_id) {
                if current_task.task.priority >= priority {
                    return Err(CoreError::InvalidInput {
                        field: "priority".to_string(),
                        reason: "Cannot preempt higher or equal priority task".to_string(),
                    });
                }
                // Preempt current task
                self.preempt_current(&mut tasks, &mut current).await?;
            }
        }

        let task_state = TaskState {
            task: GroupTaskState {
                task_id,
                parent_id: None,
                objective,
                status: sena_core::identity::TaskStatus::Assigned,
                priority,
                owner: TaskOwner::Individual(sena_core::identity::AgentId::nil()), // Will be set by caller
                required_capabilities,
                dependencies: Vec::new(),
                location,
                progress: 0.0,
                version: 1,
                created_at: Utc::now(),
                updated_at: Utc::now(),
                assigned_at: Some(Utc::now()),
                started_at: None,
                completed_at: None,
            },
            assigned_at: Utc::now(),
            started_at: None,
            deadline,
        };

        tasks.insert(task_id, task_state);
        *current = Some(task_id);

        Ok(())
    }

    /// Preempt the current task.
    async fn preempt_current(
        &self,
        tasks: &mut HashMap<TaskId, TaskState>,
        current: &mut Option<TaskId>,
    ) -> Result<(), CoreError> {
        if let Some(id) = current.take() {
            if let Some(task) = tasks.get_mut(&id) {
                task.task.status = sena_core::identity::TaskStatus::Available;
                task.task.assigned_at = None;
                task.started_at = None;
            }
        }
        Ok(())
    }

    /// Cancel a task.
    pub async fn cancel_task(&self, task_id: &TaskId, reason: String) -> Result<(), CoreError> {
        let mut tasks = self.tasks.write();
        let mut current = self.current_task.write();

        if let Some(task) = tasks.get_mut(task_id) {
            task.task.status = sena_core::identity::TaskStatus::Cancelled;
            task.task.updated_at = Utc::now();
        }

        if *current == Some(*task_id) {
            *current = None;
        }

        Ok(())
    }

    /// Get the current task.
    pub async fn current_task(&self) -> Option<GroupTaskState> {
        let current = self.current_task.read();
        if let Some(task_id) = *current {
            self.tasks.read().get(task_id).map(|t| t.task.clone())
        } else {
            None
        }
    }

    /// Update task progress.
    pub async fn update_progress(&self, action: &str, result: &ActionResult) -> Result<(), CoreError> {
        let current = self.current_task.read();
        if let Some(task_id) = *current {
            let mut tasks = self.tasks.write();
            if let Some(task) = tasks.get_mut(task_id) {
                task.task.progress = (task.task.progress + 0.1).min(1.0);
                task.task.updated_at = Utc::now();

                if task.task.progress >= 1.0 {
                    task.task.status = sena_core::identity::TaskStatus::Completed;
                    task.task.completed_at = Some(Utc::now());
                    *self.current_task.write() = None;
                } else if task.task.status == sena_core::identity::TaskStatus::Assigned {
                    task.task.status = sena_core::identity::TaskStatus::InProgress;
                    task.started_at = Some(Utc::now());
                }
            }
        }
        Ok(())
    }

    /// Get all tasks.
    pub async fn all_tasks(&self) -> Vec<GroupTaskState> {
        self.tasks.read().values().map(|t| t.task.clone()).collect()
    }

    /// Check if a task exists.
    pub async fn has_task(&self, task_id: &TaskId) -> bool {
        self.tasks.read().contains_key(task_id)
    }

    /// Get task by ID.
    pub async fn get_task(&self, task_id: &TaskId) -> Option<GroupTaskState> {
        self.tasks.read().get(task_id).map(|t| t.task.clone())
    }
}

impl Default for TaskManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Action result (re-export for convenience).
#[derive(Debug, Clone)]
pub struct ActionResult {
    pub success: bool,
    pub message: String,
    pub state_changes: Vec<StateChange>,
}

/// State change.
#[derive(Debug, Clone)]
pub struct StateChange {
    pub property: String,
    pub old_value: serde_json::Value,
    pub new_value: serde_json::Value,
}