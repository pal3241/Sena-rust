//! Group inventory management.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, GroupId, GroupType};
use sena_core::event::ItemIdentifier;
use sena_core::state::InventoryState;
use sena_core::error::CoreError;

/// Group inventory manager.
pub struct GroupInventoryManager {
    inventories: Arc<RwLock<HashMap<GroupId, GroupInventory>>>,
    agent_inventories: Arc<RwLock<HashMap<AgentId, InventoryState>>>,
    config: InventoryConfig,
}

/// Inventory configuration.
#[derive(Debug, Clone)]
pub struct InventoryConfig {
    pub max_group_storage: u32,
    pub default_sharing: bool,
}

impl Default for InventoryConfig {
    fn default() -> Self {
        Self {
            max_group_storage: 10000,
            default_sharing: true,
        }
    }
}

/// Group inventory.
#[derive(Debug, Clone)]
pub struct GroupInventory {
    pub group_id: GroupId,
    pub group_type: GroupType,
    pub items: HashMap<ItemIdentifier, u32>,
    pub reserved: HashMap<ItemIdentifier, HashMap<AgentId, u32>>,
    pub shared_chests: Vec<SharedChest>,
    pub last_updated: chrono::DateTime<chrono::Utc>,
}

/// Shared chest.
#[derive(Debug, Clone)]
pub struct SharedChest {
    pub chest_id: uuid::Uuid,
    pub position: sena_core::event::WorldPosition,
    pub items: HashMap<ItemIdentifier, u32>,
    pub owner: Option<sena_core::identity::AgentId>,
    pub access_level: AccessLevel,
}

/// Access level for shared chest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessLevel {
    Private,
    Group,
    Public,
}

impl GroupInventoryManager {
    pub fn new(config: InventoryConfig) -> Self {
        Self {
            inventories: Arc::new(RwLock::new(HashMap::new())),
            agent_inventories: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    /// Initialize inventory for group.
    pub fn initialize_inventory(&self, group_id: GroupId, group_type: GroupType) -> Result<(), CoreError> {
        let inventory = GroupInventory {
            group_id,
            group_type,
            items: HashMap::new(),
            reserved: HashMap::new(),
            shared_chests: Vec::new(),
            last_updated: chrono::Utc::now(),
        };

        self.inventories.write().insert(group_id, inventory);
        Ok(())
    }

    /// Add items to group inventory.
    pub fn add_items(&self, group_id: GroupId, items: HashMap<ItemIdentifier, u32>) -> Result<(), CoreError> {
        let mut inventories = self.inventories.write();
        let inventory = inventories.get_mut(&group_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group inventory not found".to_string(),
            })?;

        for (item, count) in items {
            *inventory.items.entry(item).or_insert(0) += count;
        }
        inventory.last_updated = chrono::Utc::now();
        Ok(())
    }

    /// Remove items from group inventory.
    pub fn remove_items(&self, group_id: GroupId, items: HashMap<ItemIdentifier, u32>) -> Result<(), CoreError> {
        let mut inventories = self.inventories.write();
        let inventory = inventories.get_mut(&group_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group inventory not found".to_string(),
            })?;

        for (item, count) in items {
            if let Some(current) = inventory.items.get_mut(&item) {
                if *current < count {
                    return Err(CoreError::ResourceNotAvailable {
                        item: item.to_string(),
                        requested: count,
                        available: *current,
                    });
                }
                *current -= count;
                if *current == 0 {
                    inventory.items.remove(&item);
                }
            } else {
                return Err(CoreError::ResourceNotAvailable {
                    item: item.to_string(),
                    requested: count,
                    available: 0,
                });
            }
        }
        inventory.last_updated = chrono::Utc::now();
        Ok(())
    }

    /// Get item count in group inventory.
    pub fn get_count(&self, group_id: &GroupId, item: &ItemIdentifier) -> u32 {
        self.inventories.read()
            .get(group_id)
            .and_then(|inv| inv.items.get(item).copied())
            .unwrap_or(0)
    }

    /// Get all items in group inventory.
    pub fn get_all_items(&self, group_id: &GroupId) -> HashMap<ItemIdentifier, u32> {
        self.inventories.read()
            .get(group_id)
            .map(|inv| inv.items.clone())
            .unwrap_or_default()
    }

    /// Update agent inventory.
    pub fn update_agent_inventory(&self, agent_id: AgentId, inventory: sena_core::state::InventoryState) {
        self.agent_inventories.write().insert(agent_id, inventory);
    }

    /// Get agent inventory.
    pub fn get_agent_inventory(&self, agent_id: &AgentId) -> Option<sena_core::state::InventoryState> {
        self.agent_inventories.read().get(agent_id).cloned()
    }

    /// Add shared chest.
    pub fn add_shared_chest(&self, group_id: GroupId, chest: SharedChest) -> Result<(), CoreError> {
        let mut inventories = self.inventories.write();
        let inventory = inventories.get_mut(&group_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group inventory not found".to_string(),
            })?;

        inventory.shared_chests.push(chest);
        inventory.last_updated = chrono::Utc::now();
        Ok(())
    }

    /// Remove shared chest.
    pub fn remove_shared_chest(&self, group_id: GroupId, chest_id: uuid::Uuid) -> Result<(), CoreError> {
        let mut inventories = self.inventories.write();
        let inventory = inventories.get_mut(&group_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group inventory not found".to_string(),
            })?;

        inventory.shared_chests.retain(|c| c.chest_id != chest_id);
        inventory.last_updated = chrono::Utc::now();
        Ok(())
    }
}

impl Default for GroupInventoryManager {
    fn default() -> Self {
        Self::new(InventoryConfig::default())
    }
}

use std::collections::HashMap;