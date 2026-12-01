//! Permission management for agents.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, GroupId};
use sena_core::state::AgentLocalState;

/// Permission manager for controlling agent actions.
pub struct PermissionManager {
    agent_permissions: Arc<RwLock<HashMap<AgentId, AgentPermissions>>>,
    group_permissions: Arc<RwLock<HashMap<GroupId, GroupPermissions>>>,
    global_permissions: GlobalPermissions,
}

/// Agent-specific permissions.
#[derive(Debug, Clone, Default)]
pub struct AgentPermissions {
    pub allowed_actions: Vec<String>,
    pub denied_actions: Vec<String>,
    pub required_approval: Vec<String>,
    pub action_limits: HashMap<String, ActionLimit>,
}

/// Action limit.
#[derive(Debug, Clone)]
pub struct ActionLimit {
    pub max_per_minute: u32,
    pub max_per_hour: u32,
    pub cooldown_seconds: u64,
}

/// Group permissions.
#[derive(Debug, Clone, Default)]
pub struct GroupPermissions {
    pub allowed_actions: Vec<String>,
    pub denied_actions: Vec<String>,
    pub required_approval: Vec<String>,
    pub role_permissions: HashMap<sena_core::identity::AgentRole, Vec<String>>,
}

/// Global permissions.
#[derive(Debug, Clone, Default)]
pub struct GlobalPermissions {
    pub default_allowed: Vec<String>,
    pub default_denied: Vec<String>,
    pub admin_actions: Vec<String>,
}

impl PermissionManager {
    pub fn new() -> Self {
        let mut global = GlobalPermissions::default();
        global.default_allowed = vec![
            "move".to_string(),
            "stop".to_string(),
            "jump".to_string(),
            "sneak".to_string(),
            "mine_block".to_string(),
            "chop_tree".to_string(),
            "dig".to_string(),
            "gather_plants".to_string(),
            "craft_item".to_string(),
            "manage_inventory".to_string(),
            "eat_food".to_string(),
            "heal".to_string(),
            "send_chat".to_string(),
            "wait".to_string(),
            "follow_path".to_string(),
        ];

        global.default_denied = vec![
            "attack_player".to_string(),
            "break_bedrock".to_string(),
            "use_command_block".to_string(),
            "modify_spawner".to_string(),
        ];

        global.admin_actions = vec![
            "admin_teleport".to_string(),
            "admin_give".to_string(),
            "admin_gamemode".to_string(),
            "admin_kick".to_string(),
            "admin_ban".to_string(),
        ];

        Self {
            agent_permissions: Arc::new(RwLock::new(HashMap::new())),
            group_permissions: Arc::new(RwLock::new(HashMap::new())),
            global_permissions: global,
        }
    }

    /// Check if agent has permission for action.
    pub async fn check_permission(
        &self,
        agent_id: AgentId,
        action_type: &str,
        state: &AgentLocalState,
    ) -> bool {
        // Check agent-specific permissions
        if let Some(perms) = self.agent_permissions.read().get(&agent_id) {
            if perms.denied_actions.contains(&action_type.to_string()) {
                return false;
            }
            if perms.allowed_actions.contains(&action_type.to_string()) {
                return true;
            }
        }

        // Check group permissions
        for group_id in &state.group_memberships {
            if let Some(perms) = self.group_permissions.read().get(group_id) {
                if perms.denied_actions.contains(&action_type.to_string()) {
                    return false;
                }
                if perms.allowed_actions.contains(&action_type.to_string()) {
                    return true;
                }

                // Check role-based permissions
                if let Some(role_perms) = perms.role_permissions.get(&state.role) {
                    if role_perms.contains(&action_type.to_string()) {
                        return true;
                    }
                }
            }
        }

        // Check global permissions
        if self.global_permissions.default_denied.contains(&action_type.to_string()) {
            // Check if agent is admin
            if self.is_admin(agent_id).await {
                return true;
            }
            return false;
        }

        if self.global_permissions.default_allowed.contains(&action_type.to_string()) {
            return true;
        }

        // Default deny for unknown actions
        false
    }

    /// Check if action requires approval.
    pub async fn requires_approval(&self, agent_id: AgentId, action_type: &str, state: &AgentLocalState) -> bool {
        // Check agent-specific
        if let Some(perms) = self.agent_permissions.read().get(&agent_id) {
            if perms.required_approval.contains(&action_type.to_string()) {
                return true;
            }
        }

        // Check group
        for group_id in &state.group_memberships {
            if let Some(perms) = self.group_permissions.read().get(group_id) {
                if perms.required_approval.contains(&action_type.to_string()) {
                    return true;
                }
            }
        }

        // Check global high-risk actions
        let high_risk = [
            "attack_entity",
            "attack_player",
            "break_bedrock",
            "use_command_block",
            "modify_spawner",
            "admin_teleport",
            "admin_give",
        ];

        high_risk.contains(&action_type)
    }

    /// Check action rate limit.
    pub async fn check_rate_limit(&self, agent_id: AgentId, action_type: &str) -> bool {
        if let Some(perms) = self.agent_permissions.read().get(&agent_id) {
            if let Some(limit) = perms.action_limits.get(action_type) {
                // In real implementation, check actual rate
                // For now, always allow
                return true;
            }
        }
        true
    }

    /// Set agent permissions.
    pub fn set_agent_permissions(&self, agent_id: AgentId, permissions: AgentPermissions) {
        self.agent_permissions.write().insert(agent_id, permissions);
    }

    /// Set group permissions.
    pub fn set_group_permissions(&self, group_id: GroupId, permissions: GroupPermissions) {
        self.group_permissions.write().insert(group_id, permissions);
    }

    /// Add allowed action for agent.
    pub fn allow_agent_action(&self, agent_id: AgentId, action: String) {
        let mut perms = self.agent_permissions.write().entry(agent_id).or_default();
        if !perms.allowed_actions.contains(&action) {
            perms.allowed_actions.push(action);
        }
        perms.denied_actions.retain(|a| a != &action);
    }

    /// Deny action for agent.
    pub fn deny_agent_action(&self, agent_id: AgentId, action: String) {
        let mut perms = self.agent_permissions.write().entry(agent_id).or_default();
        if !perms.denied_actions.contains(&action) {
            perms.denied_actions.push(action);
        }
        perms.allowed_actions.retain(|a| a != &action);
    }

    /// Require approval for agent action.
    pub fn require_approval_for_agent(&self, agent_id: AgentId, action: String) {
        let mut perms = self.agent_permissions.write().entry(agent_id).or_default();
        if !perms.required_approval.contains(&action) {
            perms.required_approval.push(action);
        }
    }

    /// Set action rate limit for agent.
    pub fn set_agent_action_limit(&self, agent_id: AgentId, action: String, limit: ActionLimit) {
        let mut perms = self.agent_permissions.write().entry(agent_id).or_default();
        perms.action_limits.insert(action, limit);
    }

    /// Check if agent is admin.
    async fn is_admin(&self, _agent_id: AgentId) -> bool {
        // In real implementation, check admin list
        false
    }

    /// Get agent permissions.
    pub fn get_agent_permissions(&self, agent_id: &AgentId) -> Option<AgentPermissions> {
        self.agent_permissions.read().get(agent_id).cloned()
    }

    /// Get group permissions.
    pub fn get_group_permissions(&self, group_id: &GroupId) -> Option<GroupPermissions> {
        self.group_permissions.read().get(group_id).cloned()
    }
}

impl Default for PermissionManager {
    fn default() -> Self {
        Self::new()
    }
}