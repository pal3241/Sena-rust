//! Group task board for task management.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{GroupId, TaskId, AgentId, TaskOwner, Priority, WorldPosition};
use sena_core::capability::Capability;
use sena_core::state::{GroupTaskState, TaskStatus};
use sena_core::error::CoreError;

/// Group task board for managing group tasks.
pub struct GroupTaskBoard {
    tasks: Arc<RwLock<HashMap<TaskId, GroupTaskState>>>,
    dependencies: Arc<RwLock<HashMap<TaskId, Vec<TaskId>>>>,
    available_tasks: Arc<RwLock<Vec<TaskId>>>,
    config: BoardConfig,
}

/// Board configuration.
#[derive(Debug, Clone)]
pub struct BoardConfig {
    pub max_tasks: usize,
    pub auto_assign: bool,
}

impl Default for BoardConfig {
    fn default() -> Self {
        Self {
            max_tasks: 1000,
            auto_assign: true,
        }
    }
}

impl GroupTaskBoard {
    pub fn new(config: BoardConfig) -> Self {
        Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
            dependencies: Arc::new(RwLock::new(HashMap::new())),
            available_tasks: Arc::new(RwLock::new(Vec::new())),
            config,
        }
    }

    /// Create a new task.
    pub fn create_task(
        &self,
        group_id: GroupId,
        objective: String,
        priority: Priority,
        required_capabilities: Vec<Capability>,
        dependencies: Vec<TaskId>,
        location: Option<WorldPosition>,
    ) -> Result<TaskId, CoreError> {
        let mut tasks = self.tasks.write();
        if tasks.len() >= self.config.max_tasks {
            return Err(CoreError::InvalidInput {
                field: "max_tasks".to_string(),
                reason: "Task board is full".to_string(),
            });
        }

        let task_id = TaskId::new();
        let task = GroupTaskState {
            task_id,
            parent_id: None,
            objective,
            status: if dependencies.is_empty() { TaskStatus::Available } else { TaskStatus::Blocked },
            priority,
            owner: TaskOwner::Group(group_id),
            required_capabilities,
            dependencies: dependencies.clone(),
            location,
            progress: 0.0,
            version: 1,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            assigned_at: None,
            started_at: None,
            completed_at: None,
        };

        // Register dependencies
        let mut deps = self.dependencies.write();
        deps.insert(task_id, dependencies.clone());

        // Update dependent tasks
        for dep_id in &dependencies {
            // Would add reverse dependency tracking
        }

        // Add to available if no dependencies
        if task.status == TaskStatus::Available {
            self.available_tasks.write().push(task_id);
        }

        tasks.insert(task_id, task);
        Ok(task_id)
    }

    /// Assign task to agent.
    pub fn assign_task(
        &self,
        task_id: &TaskId,
        agent_id: AgentId,
    ) -> Result<(), CoreError> {
        let mut tasks = self.tasks.write();
        let task = tasks.get_mut(task_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "task_id".to_string(),
                reason: "Task not found".to_string(),
            })?;

        if task.status != TaskStatus::Available && task.status != TaskStatus::Assigned {
            return Err(CoreError::InvalidInput {
                field: "task_status".to_string(),
                reason: "Task cannot be assigned in current state".to_string(),
            });
        }

        task.status = TaskStatus::Assigned;
        task.owner = sena_core::identity::TaskOwner::Individual(agent_id);
        task.assigned_at = Some(chrono::Utc::now());
        task.updated_at = chrono::Utc::now();
        task.version += 1;

        // Remove from available
        self.available_tasks.write().retain(|t| t != task_id);

        Ok(())
    }

    /// Start task execution.
    pub fn start_task(&self, task_id: &TaskId) -> Result<(), CoreError> {
        let mut tasks = self.tasks.write();
        let task = tasks.get_mut(task_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "task_id".to_string(),
                reason: "Task not found".to_string(),
            })?;

        if task.status != TaskStatus::Assigned {
            return Err(CoreError::InvalidInput {
                field: "task_status".to_string(),
                reason: "Task must be assigned before starting".to_string(),
            });
        }

        task.status = TaskStatus::InProgress;
        task.started_at = Some(chrono::Utc::now());
        task.updated_at = chrono::Utc::now();
        task.version += 1;

        Ok(())
    }

    /// Update task progress.
    pub fn update_progress(&self, task_id: &TaskId, progress: f32) -> Result<(), CoreError> {
        let mut tasks = self.tasks.write();
        let task = tasks.get_mut(task_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "task_id".to_string(),
                reason: "Task not found".to_string(),
            })?;

        task.progress = progress.clamp(0.0, 1.0);
        task.updated_at = chrono::Utc::now();
        task.version += 1;

        if task.progress >= 1.0 {
            task.status = TaskStatus::Completed;
            task.completed_at = Some(chrono::Utc::now());
        }

        Ok(())
    }

    /// Complete task.
    pub fn complete_task(&self, task_id: &TaskId) -> Result<(), CoreError> {
        let mut tasks = self.tasks.write();
        let task = tasks.get_mut(task_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "task_id".to_string(),
                reason: "Task not found".to_string(),
            })?;

        task.status = TaskStatus::Completed;
        task.progress = 1.0;
        task.completed_at = Some(chrono::Utc::now());
        task.updated_at = chrono::Utc::now();
        task.version += 1;

        // Check dependent tasks
        self.check_dependents(task_id);

        Ok(())
    }

    /// Fail task.
    pub fn fail_task(&self, task_id: &TaskId, reason: String) -> Result<(), CoreError> {
        let mut tasks = self.tasks.write();
        let task = tasks.get_mut(task_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "task_id".to_string(),
                reason: "Task not found".to_string(),
            })?;

        task.status = TaskStatus::Failed;
        task.updated_at = chrono::Utc::now();
        task.version += 1;

        Ok(())
    }

    /// Check dependent tasks.
    fn check_dependents(&self, completed_task_id: &TaskId) {
        let deps = self.dependencies.read();
        // Find tasks that depend on this one
        for (task_id, dependencies) in deps.iter() {
            if dependencies.contains(completed_task_id) {
                // Check if all dependencies are met
                let all_met = dependencies.iter().all(|dep_id| {
                    self.tasks.read().get(dep_id)
                        .map(|t| t.status == TaskStatus::Completed)
                        .unwrap_or(false)
                });

                if all_met {
                    // Unblock task
                    if let Some(task) = self.tasks.write().get_mut(task_id) {
                        if task.status == TaskStatus::Blocked {
                            task.status = TaskStatus::Available;
                            task.updated_at = chrono::Utc::now();
                            task.version += 1;
                            self.available_tasks.write().push(*task_id);
                        }
                    }
                }
            }
        }
    }

    /// Get task.
    pub fn get_task(&self, task_id: &TaskId) -> Option<sena_core::state::GroupTaskState> {
        self.tasks.read().get(task_id).cloned()
    }

    /// Get available tasks.
    pub fn get_available_tasks(&self) -> Vec<TaskId> {
        self.available_tasks.read().clone()
    }

    /// Get tasks by status.
    pub fn get_tasks_by_status(&self, status: sena_core::identity::TaskStatus) -> Vec<sena_core::state::GroupTaskState> {
        self.tasks.read().values()
            .filter(|t| t.status == status)
            .cloned()
            .collect()
    }

    /// Get tasks for group.
    pub fn get_group_tasks(&self, group_id: sena_core::identity::GroupId) -> Vec<sena_core::state::GroupTaskState> {
        self.tasks.read().values()
            .filter(|t| matches!(t.owner, sena_core::identity::TaskOwner::Group(g) if g == group_id))
            .cloned()
            .collect()
    }
}

impl Default for GroupTaskBoard {
    fn default() -> Self {
        Self::new(BoardConfig::default())
    }
}

use std::collections::HashMap;