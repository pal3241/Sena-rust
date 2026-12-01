//! Group memory storage.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{GroupId, ExperienceId, StrategyId};
use sena_core::error::CoreError;

/// Group memory storage.
pub struct GroupMemoryStorage {
    stores: Arc<RwLock<HashMap<GroupId, MemoryStore>>>,
    config: StorageConfig,
}

/// Storage configuration.
#[derive(Debug, Clone)]
pub struct StorageConfig {
    pub max_entries: usize,
    pub persistence_enabled: bool,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            max_entries: 10000,
            persistence_enabled: false,
        }
    }
}

/// Memory store for group.
#[derive(Debug, Clone, Default)]
struct MemoryStore {
    experiences: Vec<ExperienceId>,
    strategies: Vec<StrategyId>,
    custom_data: HashMap<String, Vec<u8>>,
}

impl GroupMemoryStorage {
    pub fn new(config: StorageConfig) -> Self {
        Self {
            stores: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    /// Store experience ID.
    pub fn store_experience(&self, group_id: GroupId, experience_id: ExperienceId) -> Result<(), CoreError> {
        let mut stores = self.stores.write();
        let store = stores.entry(group_id).or_default();

        if store.experiences.len() >= self.config.max_entries {
            store.experiences.remove(0);
        }

        store.experiences.push(experience_id);
        Ok(())
    }

    /// Store strategy ID.
    pub fn store_strategy(&self, group_id: GroupId, strategy_id: StrategyId) -> Result<(), CoreError> {
        let mut stores = self.stores.write();
        let store = stores.entry(group_id).or_default();

        if store.strategies.len() >= self.config.max_entries {
            store.strategies.remove(0);
        }

        store.strategies.push(strategy_id);
        Ok(())
    }

    /// Get experience IDs.
    pub fn get_experiences(&self, group_id: &GroupId) -> Vec<ExperienceId> {
        self.stores.read()
            .get(group_id)
            .map(|s| s.experiences.clone())
            .unwrap_or_default()
    }

    /// Get strategy IDs.
    pub fn get_strategies(&self, group_id: &GroupId) -> Vec<StrategyId> {
        self.stores.read()
            .get(group_id)
            .map(|s| s.strategies.clone())
            .unwrap_or_default()
    }

    /// Store custom data.
    pub fn store_data(&self, group_id: GroupId, key: String, data: Vec<u8>) -> Result<(), CoreError> {
        let mut stores = self.stores.write();
        let store = stores.entry(group_id).or_default();
        store.custom_data.insert(key, data);
        Ok(())
    }

    /// Get custom data.
    pub fn get_data(&self, group_id: &GroupId, key: &str) -> Option<Vec<u8>> {
        self.stores.read()
            .get(group_id)
            .and_then(|s| s.custom_data.get(key).cloned())
    }
}

impl Default for GroupMemoryStorage {
    fn default() -> Self {
        Self::new(StorageConfig::default())
    }
}

use std::collections::HashMap;