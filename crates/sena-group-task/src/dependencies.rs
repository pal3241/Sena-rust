//! Task dependencies management.

use std::collections::HashMap;
use sena_core::identity::TaskId;
use sena_core::error::CoreError;

/// Task dependency manager.
pub struct DependencyManager {
    dependencies: HashMap<TaskId, Vec<TaskId>>,
    dependents: HashMap<TaskId, Vec<TaskId>>,
}

impl DependencyManager {
    pub fn new() -> Self {
        Self {
            dependencies: HashMap::new(),
            dependents: HashMap::new(),
        }
    }

    /// Add dependency.
    pub fn add_dependency(&mut self, task_id: TaskId, depends_on: TaskId) -> Result<(), CoreError> {
        if task_id == depends_on {
            return Err(CoreError::InvalidInput {
                field: "dependency".to_string(),
                reason: "Task cannot depend on itself".to_string(),
            });
        }

        // Check for circular dependency
        if self.would_create_cycle(task_id, depends_on) {
            return Err(CoreError::InvalidInput {
                field: "dependency".to_string(),
                reason: "Would create circular dependency".to_string(),
            });
        }

        self.dependencies.entry(task_id).or_default().push(depends_on);
        self.dependents.entry(depends_on).or_default().push(task_id);

        Ok(())
    }

    /// Remove dependency.
    pub fn remove_dependency(&mut self, task_id: TaskId, depends_on: TaskId) -> Result<(), CoreError> {
        if let Some(deps) = self.dependencies.get_mut(&task_id) {
            deps.retain(|d| *d != depends_on);
        }
        if let Some(deps) = self.dependents.get_mut(&depends_on) {
            deps.retain(|d| *d != task_id);
        }
        Ok(())
    }

    /// Get dependencies for task.
    pub fn get_dependencies(&self, task_id: &TaskId) -> Vec<TaskId> {
        self.dependencies.get(task_id).cloned().unwrap_or_default()
    }

    /// Get dependents for task.
    pub fn get_dependents(&self, task_id: &TaskId) -> Vec<TaskId> {
        self.dependents.get(task_id).cloned().unwrap_or_default()
    }

    /// Check if all dependencies are satisfied.
    pub fn are_satisfied(&self, task_id: &TaskId, task_statuses: &std::collections::HashMap<TaskId, sena_core::identity::TaskStatus>) -> bool {
        self.dependencies.get(task_id)
            .map(|deps| deps.iter().all(|d| task_statuses.get(d) == Some(&sena_core::identity::TaskStatus::Completed)))
            .unwrap_or(true)
    }

    /// Check for cycles.
    fn would_create_cycle(&self, task_id: TaskId, new_dependency: TaskId) -> bool {
        // Check if task_id is reachable from new_dependency
        let mut visited = std::collections::HashSet::new();
        let mut stack = vec![new_dependency];

        while let Some(current) = stack.pop() {
            if current == task_id {
                return true;
            }
            if visited.insert(current) {
                if let Some(deps) = self.dependencies.get(&current) {
                    stack.extend(deps.iter().copied());
                }
            }
        }
        false
    }

    /// Get topological order.
    pub fn topological_order(&self, tasks: &[TaskId]) -> Result<Vec<TaskId>, CoreError> {
        let mut in_degree: std::collections::HashMap<TaskId, usize> = std::collections::HashMap::new();
        let mut graph: std::collections::HashMap<TaskId, Vec<TaskId>> = std::collections::HashMap::new();

        for task in tasks {
            let deps = self.dependencies.get(task).cloned().unwrap_or_default();
            in_degree.insert(*task, deps.len());
            for dep in deps {
                graph.entry(dep).or_default().push(*task);
            }
        }

        let mut queue: Vec<TaskId> = tasks.iter()
            .filter(|t| in_degree.get(t) == Some(&0))
            .copied()
            .collect();

        let mut order = Vec::new();

        while let Some(task) = queue.pop() {
            order.push(task);
            if let Some(dependents) = graph.get(&task) {
                for dep in dependents {
                    if let Some(degree) = in_degree.get_mut(&dep) {
                        *degree -= 1;
                        if *degree == 0 {
                            queue.push(dep);
                        }
                    }
                }
            }
        }

        if order.len() == tasks.len() {
            Ok(order)
        } else {
            Err(CoreError::InvalidInput {
                field: "dependencies".to_string(),
                reason: "Circular dependency detected".to_string(),
            })
        }
    }
}

impl Default for DependencyManager {
    fn default() -> Self {
        Self::new()
    }
}