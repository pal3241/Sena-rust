//! Memory access control.

use sena_core::identity::{AgentId, GroupId, ExperienceId, KnowledgeId, StrategyId};
use sena_core::event::MemoryLevel;
use sena_core::error::CoreError;

/// Memory access control.
pub struct MemoryAccess {
    // Controls access to memory levels
}

impl MemoryAccess {
    pub fn new() -> Self {
        Self {}
    }

    /// Check if agent can access memory level.
    pub fn can_access(&self, agent_id: &AgentId, level: MemoryLevel, group_id: Option<sena_core::identity::GroupId>) -> bool {
        match level {
            MemoryLevel::Agent => {
                // Agents can always access their own memory
                true
            }
            MemoryLevel::Group => {
                // Check if agent is member of group
                if let Some(gid) = group_id {
                    // Would check group membership
                    true
                } else {
                    false
                }
            }
            MemoryLevel::Swarm => {
                // Check if agent is in swarm
                true
            }
            MemoryLevel::Global => {
                // All agents can read global memory
                true
            }
        }
    }

    /// Check if agent can write to memory level.
    pub fn can_write(&self, agent_id: &AgentId, level: MemoryLevel, group_id: Option<sena_core::identity::GroupId>) -> bool {
        match level {
            MemoryLevel::Agent => true,
            MemoryLevel::Group => {
                // Only group members can write
                group_id.is_some()
            }
            MemoryLevel::Swarm => {
                // Swarm coordinators can write
                false // Simplified
            }
            MemoryLevel::Global => {
                // Only validated knowledge can be promoted
                false // Simplified
            }
        }
    }

    /// Check if knowledge can be promoted.
    pub fn can_promote(&self, from: MemoryLevel, to: MemoryLevel, knowledge_status: sena_core::event::KnowledgeStatus) -> bool {
        use MemoryLevel::*;
        use sena_core::event::KnowledgeStatus::*;

        match (from, to, knowledge_status) {
            (Agent, Group, Observed | Validated | Trusted) => true,
            (Group, Swarm, Validated | Trusted) => true,
            (Swarm, Global, Validated | Trusted) => true,
            (Agent, Global, Trusted) => true,
            _ => false,
        }
    }

    /// Get access level description.
    pub fn level_description(&self, level: MemoryLevel) -> &'static str {
        match level {
            MemoryLevel::Agent => "Agent private memory - personal experiences and strategies",
            MemoryLevel::Group => "Group shared memory - group experiences and strategies",
            MemoryLevel::Swarm => "Swarm shared memory - coordinated group knowledge",
            MemoryLevel::Global => "Global hive memory - validated knowledge for all agents",
        }
    }
}

impl Default for MemoryAccess {
    fn default() -> Self {
        Self::new()
    }
}