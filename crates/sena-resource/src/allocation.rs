//! Resource allocation for groups.

use std::collections::HashMap;
use sena_core::identity::{GroupId, AgentId, TaskId, Priority};
use sena_core::event::ItemIdentifier;
use sena_core::error::CoreError;

/// Resource allocator for groups.
pub struct ResourceAllocator {
    // Allocates resources based on group needs
}

impl ResourceAllocator {
    pub fn new() -> Self {
        Self {}
    }

    /// Allocate resources to group based on needs.
    pub fn allocate(
        &self,
        group_id: &GroupId,
        available_resources: &HashMap<ItemIdentifier, u32>,
        needs: &HashMap<ItemIdentifier, u32>,
    ) -> Result<AllocationPlan, CoreError> {
        let mut allocation = HashMap::new();
        let mut unfulfilled = HashMap::new();

        for (item, needed) in needs {
            let available = available_resources.get(item).copied().unwrap_or(0);
            let allocated = available.min(*needed);
            
            if allocated > 0 {
                allocation.insert(item.clone(), allocated);
            }
            
            if allocated < *needed {
                unfulfilled.insert(item.clone(), needed - allocated);
            }
        }

        Ok(AllocationPlan {
            group_id: *group_id,
            allocated: allocation,
            unfulfilled,
            allocated_at: chrono::Utc::now(),
        })
    }

    /// Prioritize allocations for tasks.
    pub fn prioritize_for_tasks(
        &self,
        group_resources: &HashMap<ItemIdentifier, u32>,
        tasks: &[TaskAllocationRequest],
    ) -> Vec<TaskAllocation> {
        let mut allocations = Vec::new();
        let mut remaining = group_resources.clone();

        // Sort tasks by priority
        let mut sorted_tasks = tasks.to_vec();
        sorted_tasks.sort_by(|a, b| b.priority.cmp(&a.priority));

        for request in sorted_tasks {
            let mut allocated = HashMap::new();
            let mut can_fulfill = true;

            for (item, amount) in &request.required_items {
                let available = remaining.get(item).copied().unwrap_or(0);
                if available >= *amount {
                    allocated.insert(item.clone(), *amount);
                } else {
                    can_fulfill = false;
                    break;
                }
            }

            if can_fulfill {
                // Commit allocation
                for (item, amount) in &allocated {
                    *remaining.get_mut(item).unwrap() -= amount;
                }
            } else {
                allocated.clear();
            }

            allocations.push(TaskAllocation {
                task_id: request.task_id,
                allocated,
                can_fulfill,
            });
        }

        allocations
    }
}

/// Allocation plan for group.
#[derive(Debug, Clone)]
pub struct AllocationPlan {
    pub group_id: GroupId,
    pub allocated: HashMap<ItemIdentifier, u32>,
    pub unfulfilled: HashMap<ItemIdentifier, u32>,
    pub allocated_at: chrono::DateTime<chrono::Utc>,
}

/// Task allocation request.
#[derive(Debug, Clone)]
pub struct TaskAllocationRequest {
    pub task_id: TaskId,
    pub required_items: HashMap<ItemIdentifier, u32>,
    pub priority: Priority,
}

/// Task allocation result.
#[derive(Debug, Clone)]
pub struct TaskAllocation {
    pub task_id: TaskId,
    pub allocated: HashMap<ItemIdentifier, u32>,
    pub can_fulfill: bool,
}

impl Default for ResourceAllocator {
    fn default() -> Self {
        Self::new()
    }
}