//! Resource lock manager: tracks exclusive/shared locks on resources per action.

use std::collections::{HashMap, HashSet};
use std::sync::RwLock;

use sena_core::{ActionId, LockMode, ResourceKind};

/// Manages resource locks for concurrent actions.
#[derive(Debug)]
pub struct ResourceLockManager {
    // resource -> (exclusive_holder, shared_holders)
    locks: RwLock<HashMap<ResourceKind, (Option<ActionId>, HashSet<ActionId>)>>,
}

impl ResourceLockManager {
    pub fn new() -> Self {
        Self {
            locks: RwLock::new(HashMap::new()),
        }
    }

    /// Try to acquire a lock on a resource for the given action.
    pub fn acquire(
        &self,
        action_id: ActionId,
        resource: ResourceKind,
        mode: LockMode,
    ) -> Result<(), String> {
        let mut locks = self.locks.write().unwrap();

        let (exclusive, shared) = locks
            .entry(resource)
            .or_insert_with(|| (None, HashSet::new()));

        match mode {
            LockMode::Exclusive => {
                // Exclusive requires no other holders
                if exclusive.is_some() && *exclusive != Some(action_id) {
                    return Err(format!(
                        "resource {:?} already held exclusively by {:?}",
                        resource, exclusive
                    ));
                }
                if !shared.is_empty() && !(shared.len() == 1 && shared.contains(&action_id)) {
                    return Err(format!(
                        "resource {:?} held by shared locks: {:?}",
                        resource, shared
                    ));
                }
                *exclusive = Some(action_id);
                shared.clear();
            }
            LockMode::Shared => {
                // Shared requires no exclusive holder (unless it's us)
                if let Some(holder) = *exclusive {
                    if holder != action_id {
                        return Err(format!(
                            "resource {:?} held exclusively by {:?}",
                            resource, holder
                        ));
                    }
                }
                shared.insert(action_id);
            }
        }
        Ok(())
    }

    /// Release a lock held by an action.
    pub fn release(&self, action_id: ActionId, resource: ResourceKind) {
        let mut locks = self.locks.write().unwrap();
        if let Some((exclusive, shared)) = locks.get_mut(&resource) {
            if *exclusive == Some(action_id) {
                *exclusive = None;
            }
            shared.remove(&action_id);
            // Clean up empty entries
            if exclusive.is_none() && shared.is_empty() {
                locks.remove(&resource);
            }
        }
    }

    /// Release all locks held by an action.
    pub fn release_all(&self, action_id: ActionId) {
        let mut locks = self.locks.write().unwrap();
        let resources_to_remove: Vec<_> = locks
            .iter_mut()
            .filter_map(|(resource, (exclusive, shared))| {
                if *exclusive == Some(action_id) {
                    *exclusive = None;
                }
                shared.remove(&action_id);
                if exclusive.is_none() && shared.is_empty() {
                    Some(*resource)
                } else {
                    None
                }
            })
            .collect();
        for resource in resources_to_remove {
            locks.remove(&resource);
        }
    }

    /// Check if an action holds a lock on a resource.
    pub fn holds_lock(&self, action_id: ActionId, resource: ResourceKind) -> bool {
        let locks = self.locks.read().unwrap();
        if let Some((exclusive, shared)) = locks.get(&resource) {
            return *exclusive == Some(action_id) || shared.contains(&action_id);
        }
        false
    }
}

impl Default for ResourceLockManager {
    fn default() -> Self {
        Self::new()
    }
}
