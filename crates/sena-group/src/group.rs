//! Group management.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{GroupId, AgentId, GroupType, AgentRole, TaskId, GroupStatus, Priority};
use sena_core::state::{GroupState, GroupMember, MemberStatus, GroupPerformanceMetrics};
use sena_core::error::CoreError;

/// Group manager.
pub struct GroupManager {
    groups: Arc<RwLock<HashMap<GroupId, GroupEntry>>>,
    agents_to_groups: Arc<RwLock<HashMap<AgentId, Vec<GroupId>>>>,
    config: GroupManagerConfig,
}

/// Group manager configuration.
#[derive(Debug, Clone)]
pub struct GroupManagerConfig {
    pub max_groups: usize,
    pub default_max_agents: usize,
}

impl Default for GroupManagerConfig {
    fn default() -> Self {
        Self {
            max_groups: 50,
            default_max_agents: 8,
        }
    }
}

/// Group entry.
#[derive(Debug, Clone)]
struct GroupEntry {
    state: GroupState,
    pending_invites: Vec<AgentId>,
}

impl GroupManager {
    pub fn new(config: GroupManagerConfig) -> Self {
        Self {
            groups: Arc::new(RwLock::new(HashMap::new())),
            agents_to_groups: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    /// Create a new group.
    pub fn create_group(
        &self,
        group_id: GroupId,
        group_type: GroupType,
        name: String,
        leader_id: Option<AgentId>,
        initial_members: Vec<AgentId>,
    ) -> Result<(), CoreError> {
        let mut groups = self.groups.write();
        if groups.len() >= self.config.max_groups {
            return Err(CoreError::InvalidInput {
                field: "max_groups".to_string(),
                reason: "Maximum number of groups reached".to_string(),
            });
        }

        let mut state = GroupState::new(group_id, group_type, name);
        state.status = GroupStatus::Forming;

        // Add leader
        if let Some(leader) = leader_id {
            state.leader = Some(leader);
            if let Some(member) = state.members.iter_mut().find(|m| m.agent_id == leader) {
                member.role = AgentRole::Leader;
            }
        }

        // Add initial members
        for agent_id in initial_members {
            let role = if Some(agent_id) == leader_id { AgentRole::Leader } else { AgentRole::Worker };
            state.members.push(GroupMember {
                agent_id,
                role,
                status: MemberStatus::Active,
                capabilities: sena_core::capability::CapabilityProfile::new(),
                current_task: None,
                position: None,
                health_ratio: 1.0,
                last_seen: chrono::Utc::now(),
                join_time: chrono::Utc::now(),
                contribution_score: 0.0,
            });
        }

        groups.insert(group_id, GroupEntry {
            state,
            pending_invites: Vec::new(),
        });

        // Update agent-to-group mapping
        let mut agent_groups = self.agents_to_groups.write();
        for agent_id in initial_members {
            agent_groups.entry(agent_id).or_default().push(group_id);
        }

        Ok(())
    }

    /// Disband a group.
    pub fn disband_group(&self, group_id: &GroupId, reason: String) -> Result<(), CoreError> {
        let mut groups = self.groups.write();
        let entry = groups.remove(group_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group not found".to_string(),
            })?;

        // Update agent-to-group mapping
        let mut agent_groups = self.agents_to_groups.write();
        for member in &entry.state.members {
            if let Some(groups_vec) = agent_groups.get_mut(&member.agent_id) {
                groups_vec.retain(|g| g != group_id);
            }
        }

        Ok(())
    }

    /// Get group state.
    pub fn get_group(&self, group_id: &GroupId) -> Option<GroupState> {
        self.groups.read().get(group_id).map(|e| e.state.clone())
    }

    /// Add member to group.
    pub fn add_member(
        &self,
        group_id: &GroupId,
        agent_id: AgentId,
        role: AgentRole,
    ) -> Result<(), CoreError> {
        let mut groups = self.groups.write();
        let entry = groups.get_mut(group_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group not found".to_string(),
            })?;

        // Check max agents
        if entry.state.members.len() >= self.config.default_max_agents {
            return Err(CoreError::InvalidInput {
                field: "max_agents".to_string(),
                reason: "Group is full".to_string(),
            });
        }

        // Check if already member
        if entry.state.members.iter().any(|m| m.agent_id == agent_id) {
            return Err(CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent already in group".to_string(),
            });
        }

        entry.state.members.push(GroupMember {
            agent_id,
            role,
            status: MemberStatus::Active,
            capabilities: sena_core::capability::CapabilityProfile::new(),
            current_task: None,
            position: None,
            health_ratio: 1.0,
            last_seen: chrono::Utc::now(),
            join_time: chrono::Utc::now(),
            contribution_score: 0.0,
        });

        // Update agent-to-group mapping
        self.agents_to_groups.write().entry(agent_id).or_default().push(*group_id);

        Ok(())
    }

    /// Remove member from group.
    pub fn remove_member(&self, group_id: &GroupId, agent_id: &AgentId, reason: String) -> Result<(), CoreError> {
        let mut groups = self.groups.write();
        let entry = groups.get_mut(group_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group not found".to_string(),
            })?;

        entry.state.members.retain(|m| &m.agent_id != agent_id);

        // Update agent-to-group mapping
        if let Some(groups_vec) = self.agents_to_groups.write().get_mut(agent_id) {
            groups_vec.retain(|g| g != group_id);
        }

        // Check if group should be disbanded
        if entry.state.members.is_empty() {
            drop(groups); // Release lock
            self.disband_group(group_id, reason)?;
        }

        Ok(())
    }

    /// Change member role.
    pub fn change_member_role(&self, group_id: &GroupId, agent_id: &AgentId, new_role: AgentRole) -> Result<(), CoreError> {
        let mut groups = self.groups.write();
        let entry = groups.get_mut(group_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group not found".to_string(),
            })?;

        if let Some(member) = entry.state.members.iter_mut().find(|m| &m.agent_id == agent_id) {
            member.role = new_role;
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent not in group".to_string(),
            })
        }
    }

    /// Set group leader.
    pub fn set_leader(&self, group_id: &GroupId, agent_id: AgentId) -> Result<(), CoreError> {
        let mut groups = self.groups.write();
        let entry = groups.get_mut(group_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group not found".to_string(),
            })?;

        // Update old leader role
        if let Some(old_leader) = entry.state.leader {
            if let Some(member) = entry.state.members.iter_mut().find(|m| m.agent_id == old_leader) {
                member.role = AgentRole::Worker;
            }
        }

        // Set new leader
        entry.state.leader = Some(agent_id);
        if let Some(member) = entry.state.members.iter_mut().find(|m| m.agent_id == agent_id) {
            member.role = AgentRole::Leader;
        }

        Ok(())
    }

    /// Update group status.
    pub fn update_status(&self, group_id: &GroupId, status: GroupStatus) -> Result<(), CoreError> {
        let mut groups = self.groups.write();
        let entry = groups.get_mut(group_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group not found".to_string(),
            })?;

        entry.state.status = status;
        Ok(())
    }

    /// Assign objective to group.
    pub fn assign_objective(&self, group_id: &GroupId, task_id: TaskId) -> Result<(), CoreError> {
        let mut groups = self.groups.write();
        let entry = groups.get_mut(group_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group not found".to_string(),
            })?;

        entry.state.objective = Some(task_id);
        Ok(())
    }

    /// Get active members.
    pub fn get_active_members(&self, group_id: &GroupId) -> Vec<AgentId> {
        self.groups.read()
            .get(group_id)
            .map(|e| e.state.members.iter()
                .filter(|m| m.status == sena_core::state::MemberStatus::Active)
                .map(|m| m.agent_id)
                .collect())
            .unwrap_or_default()
    }

    /// Get groups for agent.
    pub fn get_agent_groups(&self, agent_id: &AgentId) -> Vec<GroupId> {
        self.agents_to_groups.read()
            .get(agent_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Get all groups.
    pub fn all_groups(&self) -> Vec<GroupState> {
        self.groups.read().values().map(|e| e.state.clone()).collect()
    }

    /// Get groups by type.
    pub fn groups_by_type(&self, group_type: sena_core::identity::GroupType) -> Vec<GroupState> {
        self.groups.read().values()
            .filter(|e| e.state.group_type == group_type)
            .map(|e| e.state.clone())
            .collect()
    }
}

impl Default for GroupManager {
    fn default() -> Self {
        Self::new(GroupManagerConfig::default())
    }
}

use std::collections::HashMap;