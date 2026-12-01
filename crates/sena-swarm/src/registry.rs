//! Swarm registry for managing swarms.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{SwarmId, GroupId, GroupType, AgentId};
use sena_core::state::{SwarmState, SwarmStatus, SwarmPerformance};
use sena_core::error::CoreError;

/// Swarm registry for managing all swarms.
pub struct SwarmRegistry {
    swarms: Arc<RwLock<HashMap<SwarmId, SwarmEntry>>>,
    groups_by_swarm: Arc<RwLock<HashMap<SwarmId, Vec<GroupId>>>>,
    agents_by_swarm: Arc<RwLock<HashMap<SwarmId, Vec<AgentId>>>>,
    config: RegistryConfig,
}

/// Registry configuration.
#[derive(Debug, Clone)]
pub struct RegistryConfig {
    pub max_swarms: usize,
    pub default_capacity: usize,
}

impl Default for RegistryConfig {
    fn default() -> Self {
        Self {
            max_swarms: 10,
            default_capacity: 50,
        }
    }
}

/// Swarm entry in registry.
#[derive(Debug, Clone)]
pub struct SwarmEntry {
    pub state: SwarmState,
    pub groups: Vec<GroupId>,
    pub agents: Vec<AgentId>,
}

impl SwarmRegistry {
    pub fn new(config: RegistryConfig) -> Self {
        Self {
            swarms: Arc::new(RwLock::new(HashMap::new())),
            groups_by_swarm: Arc::new(RwLock::new(HashMap::new())),
            agents_by_swarm: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    /// Register a new swarm.
    pub fn register_swarm(
        &self,
        swarm_id: SwarmId,
        swarm_type: GroupType,
        capacity: usize,
    ) -> Result<(), CoreError> {
        let mut swarms = self.swarms.write();
        if swarms.len() >= self.config.max_swarms {
            return Err(CoreError::InvalidInput {
                field: "max_swarms".to_string(),
                reason: "Maximum number of swarms reached".to_string(),
            });
        }

        let state = SwarmState {
            swarm_id,
            swarm_type,
            groups: Vec::new(),
            capacity,
            current_objective: None,
            status: SwarmStatus::Forming,
            performance: SwarmPerformance::default(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        let entry = SwarmEntry {
            state,
            groups: Vec::new(),
            agents: Vec::new(),
        };

        swarms.insert(swarm_id, entry);
        self.groups_by_swarm.write().insert(swarm_id, Vec::new());
        self.agents_by_swarm.write().insert(swarm_id, Vec::new());

        Ok(())
    }

    /// Unregister a swarm.
    pub fn unregister_swarm(&self, swarm_id: &SwarmId) -> Result<(), CoreError> {
        let mut swarms = self.swarms.write();
        if swarms.remove(swarm_id).is_none() {
            return Err(CoreError::InvalidInput {
                field: "swarm_id".to_string(),
                reason: "Swarm not found".to_string(),
            });
        }
        self.groups_by_swarm.write().remove(swarm_id);
        self.agents_by_swarm.write().remove(swarm_id);
        Ok(())
    }

    /// Get swarm state.
    pub fn get_swarm(&self, swarm_id: &SwarmId) -> Option<SwarmState> {
        self.swarms.read().get(swarm_id).map(|e| e.state.clone())
    }

    /// Update swarm state.
    pub fn update_swarm(&self, swarm_id: &SwarmId, state: SwarmState) -> Result<(), CoreError> {
        let mut swarms = self.swarms.write();
        if let Some(entry) = swarms.get_mut(swarm_id) {
            entry.state = state;
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "swarm_id".to_string(),
                reason: "Swarm not found".to_string(),
            })
        }
    }

    /// Add group to swarm.
    pub fn add_group(&self, swarm_id: &SwarmId, group_id: GroupId) -> Result<(), CoreError> {
        let mut swarms = self.swarms.write();
        let mut groups = self.groups_by_swarm.write();

        if let Some(entry) = swarms.get_mut(swarm_id) {
            if !entry.groups.contains(&group_id) {
                entry.groups.push(group_id);
                entry.state.groups.push(group_id);
            }
            groups.entry(*swarm_id).or_default().push(group_id);
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "swarm_id".to_string(),
                reason: "Swarm not found".to_string(),
            })
        }
    }

    /// Remove group from swarm.
    pub fn remove_group(&self, swarm_id: &SwarmId, group_id: &GroupId) -> Result<(), CoreError> {
        let mut swarms = self.swarms.write();
        let mut groups = self.groups_by_swarm.write();

        if let Some(entry) = swarms.get_mut(swarm_id) {
            entry.groups.retain(|g| g != group_id);
            entry.state.groups.retain(|g| g != group_id);
            if let Some(groups_vec) = groups.get_mut(swarm_id) {
                groups_vec.retain(|g| g != group_id);
            }
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "swarm_id".to_string(),
                reason: "Swarm not found".to_string(),
            })
        }
    }

    /// Add agent to swarm.
    pub fn add_agent(&self, swarm_id: &SwarmId, agent_id: AgentId) -> Result<(), CoreError> {
        let mut swarms = self.swarms.write();
        let mut agents = self.agents_by_swarm.write();

        if let Some(entry) = swarms.get_mut(swarm_id) {
            if !entry.agents.contains(&agent_id) {
                entry.agents.push(agent_id);
            }
            agents.entry(*swarm_id).or_default().push(agent_id);
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "swarm_id".to_string(),
                reason: "Swarm not found".to_string(),
            })
        }
    }

    /// Remove agent from swarm.
    pub fn remove_agent(&self, swarm_id: &SwarmId, agent_id: &AgentId) -> Result<(), CoreError> {
        let mut swarms = self.swarms.write();
        let mut agents = self.agents_by_swarm.write();

        if let Some(entry) = swarms.get_mut(swarm_id) {
            entry.agents.retain(|a| a != agent_id);
            if let Some(agents_vec) = agents.get_mut(swarm_id) {
                agents_vec.retain(|a| a != agent_id);
            }
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "swarm_id".to_string(),
                reason: "Swarm not found".to_string(),
            })
        }
    }

    /// Get groups in swarm.
    pub fn get_groups(&self, swarm_id: &SwarmId) -> Vec<GroupId> {
        self.groups_by_swarm.read().get(swarm_id).cloned().unwrap_or_default()
    }

    /// Get agents in swarm.
    pub fn get_agents(&self, swarm_id: &SwarmId) -> Vec<AgentId> {
        self.agents_by_swarm.read().get(swarm_id).cloned().unwrap_or_default()
    }

    /// Find swarms by type.
    pub fn find_by_type(&self, swarm_type: sena_core::identity::GroupType) -> Vec<SwarmState> {
        self.swarms.read().values()
            .filter(|e| e.state.swarm_type == swarm_type)
            .map(|e| e.state.clone())
            .collect()
    }

    /// Find swarms with capacity.
    pub fn find_with_capacity(&self, min_capacity: usize) -> Vec<SwarmState> {
        self.swarms.read().values()
            .filter(|e| e.state.capacity >= min_capacity && e.state.status == SwarmStatus::Active)
            .map(|e| e.state.clone())
            .collect()
    }

    /// Get all swarms.
    pub fn all_swarms(&self) -> Vec<SwarmState> {
        self.swarms.read().values().map(|e| e.state.clone()).collect()
    }

    /// Get swarm count.
    pub fn count(&self) -> usize {
        self.swarms.read().len()
    }
}

impl Default for SwarmRegistry {
    fn default() -> Self {
        Self::new(RegistryConfig::default())
    }
}

use std::collections::HashMap;