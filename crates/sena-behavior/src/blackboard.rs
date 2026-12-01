//! Behavior Tree blackboard for shared data.

use std::collections::HashMap;
use std::any::Any;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::AgentId;
use sena_core::state::AgentLocalState;

/// Blackboard for sharing data between behavior tree nodes.
pub struct Blackboard {
    data: Arc<RwLock<HashMap<String, Box<dyn Any + Send + Sync>>>>,
    agent_data: Arc<RwLock<HashMap<AgentId, HashMap<String, Box<dyn Any + Send + Sync>>>>>,
}

impl Blackboard {
    pub fn new() -> Self {
        Self {
            data: Arc::new(RwLock::new(HashMap::new())),
            agent_data: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Set a value on the global blackboard.
    pub fn set<T: Any + Send + Sync>(&self, key: impl Into<String>, value: T) {
        self.data.write().insert(key.into(), Box::new(value));
    }

    /// Get a value from the global blackboard.
    pub fn get<T: Any + Send + Sync + 'static>(&self, key: &str) -> Option<T> {
        self.data.read()
            .get(key)
            .and_then(|v| v.downcast_ref::<T>().cloned())
    }

    /// Remove a value from the global blackboard.
    pub fn remove(&self, key: &str) -> Option<Box<dyn Any + Send + Sync>> {
        self.data.write().remove(key)
    }

    /// Set a value for a specific agent.
    pub fn set_agent<T: Any + Send + Sync>(&self, agent_id: AgentId, key: impl Into<String>, value: T) {
        self.agent_data.write()
            .entry(agent_id)
            .or_default()
            .insert(key.into(), Box::new(value));
    }

    /// Get a value for a specific agent.
    pub fn get_agent<T: Any + Send + Sync + 'static>(&self, agent_id: &AgentId, key: &str) -> Option<T> {
        self.agent_data.read()
            .get(agent_id)
            .and_then(|map| map.get(key))
            .and_then(|v| v.downcast_ref::<T>().cloned())
    }

    /// Remove a value for a specific agent.
    pub fn remove_agent(&self, agent_id: &AgentId, key: &str) -> Option<Box<dyn Any + Send + Sync>> {
        self.agent_data.write()
            .get_mut(agent_id)
            .and_then(|map| map.remove(key))
    }

    /// Clear all data for an agent.
    pub fn clear_agent(&self, agent_id: &AgentId) {
        self.agent_data.write().remove(agent_id);
    }

    /// Check if key exists globally.
    pub fn has(&self, key: &str) -> bool {
        self.data.read().contains_key(key)
    }

    /// Check if key exists for agent.
    pub fn has_agent(&self, agent_id: &AgentId, key: &str) -> bool {
        self.agent_data.read()
            .get(agent_id)
            .map(|map| map.contains_key(key))
            .unwrap_or(false)
    }

    /// Get all keys for agent.
    pub fn agent_keys(&self, agent_id: &AgentId) -> Vec<String> {
        self.agent_data.read()
            .get(agent_id)
            .map(|map| map.keys().cloned().collect())
            .unwrap_or_default()
    }
}

impl Default for Blackboard {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper functions for common blackboard operations.
impl Blackboard {
    /// Set agent state.
    pub fn set_agent_state(&self, agent_id: AgentId, state: AgentLocalState) {
        self.set_agent(agent_id, "agent_state", state);
    }

    /// Get agent state.
    pub fn get_agent_state(&self, agent_id: &AgentId) -> Option<AgentLocalState> {
        self.get_agent(agent_id, "agent_state")
    }

    /// Set health ratio.
    pub fn set_health_ratio(&self, agent_id: AgentId, ratio: f32) {
        self.set_agent(agent_id, "health_ratio", ratio);
    }

    /// Get health ratio.
    pub fn get_health_ratio(&self, agent_id: &AgentId) -> Option<f32> {
        self.get_agent(agent_id, "health_ratio")
    }

    /// Set hunger ratio.
    pub fn set_hunger_ratio(&self, agent_id: AgentId, ratio: f32) {
        self.set_agent(agent_id, "hunger_ratio", ratio);
    }

    /// Get hunger ratio.
    pub fn get_hunger_ratio(&self, agent_id: &AgentId) -> Option<f32> {
        self.get_agent(agent_id, "hunger_ratio")
    }

    /// Set threat level.
    pub fn set_threat_level(&self, agent_id: AgentId, level: u8) {
        self.set_agent(agent_id, "threat_level", level);
    }

    /// Get threat level.
    pub fn get_threat_level(&self, agent_id: &AgentId) -> Option<u8> {
        self.get_agent(agent_id, "threat_level")
    }

    /// Set inventory full flag.
    pub fn set_inventory_full(&self, agent_id: AgentId, full: bool) {
        self.set_agent(agent_id, "inventory_not_full", !full);
    }

    /// Get inventory full flag.
    pub fn get_inventory_not_full(&self, agent_id: &AgentId) -> Option<bool> {
        self.get_agent(agent_id, "inventory_not_full")
    }

    /// Set has pickaxe.
    pub fn set_has_pickaxe(&self, agent_id: AgentId, has: bool) {
        self.set_agent(agent_id, "has_pickaxe", has);
    }

    /// Get has pickaxe.
    pub fn get_has_pickaxe(&self, agent_id: &AgentId) -> Option<bool> {
        self.get_agent(agent_id, "has_pickaxe")
    }

    /// Set target ore found.
    pub fn set_target_ore_found(&self, agent_id: AgentId, found: bool) {
        self.set_agent(agent_id, "target_ore_found", found);
    }

    /// Get target ore found.
    pub fn get_target_ore_found(&self, agent_id: &AgentId) -> Option<bool> {
        self.get_agent(agent_id, "target_ore_found")
    }
}