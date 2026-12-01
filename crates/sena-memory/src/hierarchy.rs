//! Memory hierarchy for Sena.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, GroupId, SwarmId, ExperienceId, KnowledgeId, StrategyId};
use sena_core::event::MemoryLevel;
use sena_core::state::KnowledgeEntry;
use sena_core::error::CoreError;

/// Memory hierarchy manager.
pub struct MemoryHierarchy {
    agent_memories: Arc<RwLock<HashMap<AgentId, AgentMemory>>>,
    group_memories: Arc<RwLock<HashMap<GroupId, GroupMemory>>>,
    global_memory: Arc<RwLock<GlobalMemory>>,
    config: HierarchyConfig,
}

/// Hierarchy configuration.
#[derive(Debug, Clone)]
pub struct HierarchyConfig {
    pub max_agent_experiences: usize,
    pub max_group_experiences: usize,
    pub max_global_knowledge: usize,
}

impl Default for HierarchyConfig {
    fn default() -> Self {
        Self {
            max_agent_experiences: 10000,
            max_group_experiences: 50000,
            max_global_knowledge: 100000,
        }
    }
}

/// Agent memory.
#[derive(Debug, Clone, Default)]
pub struct AgentMemory {
    pub agent_id: sena_core::identity::AgentId,
    pub episodic: Vec<ExperienceId>,
    pub semantic: Vec<KnowledgeId>,
    pub procedural: Vec<StrategyId>,
    pub social: Vec<SocialMemoryEntry>,
    pub personal_strategy: Vec<StrategyId>,
}

/// Social memory entry.
#[derive(Debug, Clone)]
pub struct SocialMemoryEntry {
    pub entity_id: String,
    pub entity_type: String,
    pub interactions: Vec<InteractionRecord>,
    pub trust_level: sena_core::event::TrustLevel,
    pub last_interaction: chrono::DateTime<chrono::Utc>,
}

/// Interaction record.
#[derive(Debug, Clone)]
pub struct InteractionRecord {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub interaction_type: String,
    pub outcome: String,
    pub sentiment: f32,
}

/// Group memory.
#[derive(Debug, Clone, Default)]
pub struct GroupMemory {
    pub group_id: sena_core::identity::GroupId,
    pub experiences: Vec<ExperienceId>,
    pub strategies: Vec<StrategyId>,
    pub discoveries: Vec<GroupDiscovery>,
    pub lessons_learned: Vec<String>,
    pub coordination_patterns: HashMap<String, f32>,
}

/// Group discovery.
#[derive(Debug, Clone)]
pub struct GroupDiscovery {
    pub discovery_id: uuid::Uuid,
    pub description: String,
    pub location: sena_core::event::WorldPosition,
    pub discovery_type: sena_core::event::DiscoveryType,
    pub confidence: f32,
    pub discovered_by: Vec<sena_core::identity::AgentId>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Global memory.
#[derive(Debug, Clone, Default)]
pub struct GlobalMemory {
    pub knowledge: HashMap<KnowledgeId, KnowledgeEntry>,
    pub strategies: HashMap<StrategyId, StrategyEntry>,
    pub validation_queue: Vec<KnowledgeId>,
    pub revoked: Vec<KnowledgeId>,
}

/// Strategy entry.
#[derive(Debug, Clone)]
pub struct StrategyEntry {
    pub strategy_id: StrategyId,
    pub name: String,
    pub version: u32,
    pub description: String,
    pub conditions: Vec<String>,
    pub required_capabilities: Vec<sena_core::capability::Capability>,
    pub required_resources: Vec<sena_core::event::ItemIdentifier>,
    pub expected_outcome: String,
    pub failure_conditions: Vec<String>,
    pub risk_level: sena_core::state::RiskLevel,
    pub confidence: f32,
    pub validation_status: sena_core::state::StrategyValidationStatus,
    pub performance_history: Vec<StrategyPerformance>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Strategy performance.
#[derive(Debug, Clone)]
pub struct StrategyPerformance {
    pub context: String,
    pub success: bool,
    pub duration_ms: u64,
    pub resource_cost: f32,
    pub risk_realized: f32,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl MemoryHierarchy {
    pub fn new(config: HierarchyConfig) -> Self {
        Self {
            agent_memories: Arc::new(RwLock::new(HashMap::new())),
            group_memories: Arc::new(RwLock::new(HashMap::new())),
            global_memory: Arc::new(RwLock::new(GlobalMemory::default())),
            config,
        }
    }

    /// Initialize agent memory.
    pub fn init_agent(&self, agent_id: AgentId) -> Result<(), CoreError> {
        let mut memories = self.agent_memories.write();
        if memories.contains_key(&agent_id) {
            return Err(sena_core::error::CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent memory already initialized".to_string(),
            });
        }
        memories.insert(agent_id, AgentMemory {
            agent_id,
            ..Default::default()
        });
        Ok(())
    }

    /// Initialize group memory.
    pub fn init_group(&self, group_id: GroupId) -> Result<(), CoreError> {
        let mut memories = self.group_memories.write();
        if memories.contains_key(&group_id) {
            return Err(sena_core::error::CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group memory already initialized".to_string(),
            });
        }
        memories.insert(group_id, GroupMemory::default());
        Ok(())
    }

    /// Add experience to agent.
    pub fn add_agent_experience(&self, agent_id: AgentId, experience_id: ExperienceId) -> Result<(), CoreError> {
        let mut memories = self.agent_memories.write();
        let memory = memories.get_mut(&agent_id)
            .ok_or_else(|| sena_core::error::CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent memory not found".to_string(),
            })?;

        if memory.episodic.len() >= self.config.max_agent_experiences {
            memory.episodic.remove(0);
        }
        memory.episodic.push(experience_id);
        Ok(())
    }

    /// Add experience to group.
    pub fn add_group_experience(&self, group_id: GroupId, experience_id: ExperienceId) -> Result<(), CoreError> {
        let mut memories = self.group_memories.write();
        let memory = memories.get_mut(&group_id)
            .ok_or_else(|| sena_core::error::CoreError::InvalidInput {
                field: "group_id".to_string(),
                reason: "Group memory not found".to_string(),
            })?;

        if memory.experiences.len() >= self.config.max_group_experiences {
            memory.experiences.remove(0);
        }
        memory.experiences.push(experience_id);
        Ok(())
    }

    /// Add knowledge to global memory.
    pub fn add_global_knowledge(&self, knowledge: sena_core::state::KnowledgeEntry) -> Result<(), CoreError> {
        let mut memory = self.global_memory.write();
        if memory.knowledge.len() >= self.config.max_global_knowledge {
            // Remove oldest unvalidated knowledge
            if let Some(oldest) = memory.knowledge.values()
                .filter(|k| k.status == sena_core::event::KnowledgeStatus::Unverified)
                .min_by_key(|k| k.created_at)
                .map(|k| k.knowledge_id) {
                memory.knowledge.remove(&oldest);
            }
        }
        memory.knowledge.insert(knowledge.knowledge_id, knowledge);
        Ok(())
    }

    /// Get agent memory.
    pub fn get_agent_memory(&self, agent_id: &AgentId) -> Option<AgentMemory> {
        self.agent_memories.read().get(agent_id).cloned()
    }

    /// Get group memory.
    pub fn get_group_memory(&self, group_id: &GroupId) -> Option<GroupMemory> {
        self.group_memories.read().get(group_id).cloned()
    }

    /// Get global memory.
    pub fn get_global_memory(&self) -> GlobalMemory {
        self.global_memory.read().clone()
    }

    /// Promote knowledge from agent to group.
    pub fn promote_agent_to_group(&self, agent_id: AgentId, group_id: GroupId, experience_id: ExperienceId) -> Result<(), CoreError> {
        // Verify agent has experience
        let agent_mem = self.get_agent_memory(&agent_id)
            .ok_or_else(|| sena_core::error::CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent memory not found".to_string(),
            })?;

        if !agent_mem.episodic.contains(&experience_id) {
            return Err(sena_core::error::CoreError::InvalidInput {
                field: "experience_id".to_string(),
                reason: "Experience not found in agent memory".to_string(),
            });
        }

        // Add to group
        self.add_group_experience(group_id, experience_id)
    }

    /// Promote knowledge from group to global.
    pub fn promote_group_to_global(&self, group_id: GroupId, experience_ids: Vec<ExperienceId>) -> Result<Vec<KnowledgeId>, CoreError> {
        // In real implementation, would validate experiences and create knowledge entries
        Ok(Vec::new())
    }
}

impl Default for MemoryHierarchy {
    fn default() -> Self {
        Self::new(HierarchyConfig::default())
    }
}

use std::collections::HashMap;