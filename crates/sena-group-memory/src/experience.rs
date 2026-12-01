//! Group experience capture and storage.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{GroupId, AgentId, ExperienceId, TaskId};
use sena_core::event::ExperienceType;
use sena_core::state::GroupState;
use sena_core::error::CoreError;

/// Group experience manager.
pub struct GroupExperienceManager {
    experiences: Arc<RwLock<HashMap<GroupId, GroupExperienceStore>>>,
    config: ExperienceConfig,
}

/// Experience configuration.
#[derive(Debug, Clone)]
pub struct ExperienceConfig {
    pub max_experiences_per_group: usize,
    pub retention_days: u32,
}

impl Default for ExperienceConfig {
    fn default() -> Self {
        Self {
            max_experiences_per_group: 10000,
            retention_days: 30,
        }
    }
}

/// Group experience store.
#[derive(Debug, Clone)]
struct GroupExperienceStore {
    experiences: Vec<GroupExperience>,
    strategies: Vec<GroupStrategy>,
    discoveries: Vec<GroupDiscovery>,
    lessons_learned: Vec<String>,
}

/// Group experience.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupExperience {
    pub experience_id: ExperienceId,
    pub group_id: GroupId,
    pub task_id: Option<TaskId>,
    pub event_type: sena_core::event::ExperienceType,
    pub participants: Vec<AgentId>,
    pub outcome: sena_core::event::ExperienceOutcome,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub context: GroupExperienceContext,
}

/// Group experience context.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupExperienceContext {
    pub group_size: usize,
    pub group_type: sena_core::identity::GroupType,
    pub objective: String,
    pub threats_encountered: Vec<String>,
    pub resources_used: std::collections::HashMap<String, u32>,
}

/// Group strategy from experience.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupStrategy {
    pub strategy_id: sena_core::identity::StrategyId,
    pub group_id: GroupId,
    pub name: String,
    pub description: String,
    pub conditions: Vec<String>,
    pub required_capabilities: Vec<sena_core::capability::Capability>,
    pub expected_outcome: String,
    pub success_rate: f32,
    pub usage_count: u64,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Group discovery.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupDiscovery {
    pub discovery_id: uuid::Uuid,
    pub group_id: GroupId,
    pub description: String,
    pub location: sena_core::event::WorldPosition,
    pub discovery_type: sena_core::event::DiscoveryType,
    pub confidence: f32,
    pub discovered_by: Vec<sena_core::identity::AgentId>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl GroupExperienceManager {
    pub fn new(config: ExperienceConfig) -> Self {
        Self {
            experiences: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    /// Record group experience.
    pub fn record_experience(&self, experience: GroupExperience) -> Result<(), CoreError> {
        let mut stores = self.experiences.write();
        let store = stores.entry(experience.group_id).or_insert_with(|| GroupExperienceStore {
            experiences: Vec::new(),
            strategies: Vec::new(),
            discoveries: Vec::new(),
            lessons_learned: Vec::new(),
        });

        if store.experiences.len() >= self.config.max_experiences_per_group {
            store.experiences.remove(0);
        }

        store.experiences.push(experience);
        Ok(())
    }

    /// Add strategy from experience.
    pub fn add_strategy(&self, strategy: GroupStrategy) -> Result<(), CoreError> {
        let mut stores = self.experiences.write();
        let store = stores.entry(strategy.group_id).or_insert_with(|| GroupExperienceStore {
            experiences: Vec::new(),
            strategies: Vec::new(),
            discoveries: Vec::new(),
            lessons_learned: Vec::new(),
        });

        store.strategies.push(strategy);
        Ok(())
    }

    /// Add discovery.
    pub fn add_discovery(&self, discovery: GroupDiscovery) -> Result<(), CoreError> {
        let mut stores = self.experiences.write();
        let store = stores.entry(discovery.group_id).or_insert_with(|| GroupExperienceStore {
            experiences: Vec::new(),
            strategies: Vec::new(),
            discoveries: Vec::new(),
            lessons_learned: Vec::new(),
        });

        store.discoveries.push(discovery);
        Ok(())
    }

    /// Add lesson learned.
    pub fn add_lesson(&self, group_id: GroupId, lesson: String) -> Result<(), CoreError> {
        let mut stores = self.experiences.write();
        let store = stores.entry(group_id).or_insert_with(|| GroupExperienceStore {
            experiences: Vec::new(),
            strategies: Vec::new(),
            discoveries: Vec::new(),
            lessons_learned: Vec::new(),
        });

        store.lessons_learned.push(lesson);
        Ok(())
    }

    /// Get experiences for group.
    pub fn get_experiences(&self, group_id: &GroupId, limit: usize) -> Vec<GroupExperience> {
        self.experiences.read()
            .get(group_id)
            .map(|s| s.experiences.iter().rev().take(limit).cloned().collect())
            .unwrap_or_default()
    }

    /// Get strategies for group.
    pub fn get_strategies(&self, group_id: &GroupId) -> Vec<GroupStrategy> {
        self.experiences.read()
            .get(group_id)
            .map(|s| s.strategies.clone())
            .unwrap_or_default()
    }

    /// Get discoveries for group.
    pub fn get_discoveries(&self, group_id: &GroupId) -> Vec<GroupDiscovery> {
        self.experiences.read()
            .get(group_id)
            .map(|s| s.discoveries.clone())
            .unwrap_or_default()
    }

    /// Get lessons learned.
    pub fn get_lessons(&self, group_id: &GroupId) -> Vec<String> {
        self.experiences.read()
            .get(group_id)
            .map(|s| s.lessons_learned.clone())
            .unwrap_or_default()
    }

    /// Cleanup old experiences.
    pub fn cleanup_old(&self, max_age: chrono::Duration) -> usize {
        let cutoff = chrono::Utc::now() - max_age;
        let mut removed = 0;

        let mut stores = self.experiences.write();
        for store in stores.values_mut() {
            let initial_len = store.experiences.len();
            store.experiences.retain(|e| e.timestamp > cutoff);
            removed += initial_len - store.experiences.len();
        }

        removed
    }
}

impl Default for GroupExperienceManager {
    fn default() -> Self {
        Self::new(ExperienceConfig::default())
    }
}

use std::collections::HashMap;
use serde::{Deserialize, Serialize};