//! Retrieval search implementations.

use sena_core::state::KnowledgeEntry;
use sena_core::identity::{AgentId, GroupId};
use sena_core::state::AgentLocalState;

/// Search engine for knowledge retrieval.
pub struct KnowledgeSearch {
    // Searches knowledge base
}

impl KnowledgeSearch {
    pub fn new() -> Self {
        Self {}
    }

    /// Exact match search.
    pub fn exact_search(
        &self,
        entries: &[sena_core::state::KnowledgeEntry],
        query: &str,
    ) -> Vec<&sena_core::state::KnowledgeEntry> {
        entries.iter()
            .filter(|e| e.description.contains(query))
            .collect()
    }

    /// Contextual search based on agent state.
    pub fn contextual_search(
        &self,
        entries: &[sena_core::state::KnowledgeEntry],
        agent_state: &sena_core::state::AgentLocalState,
    ) -> Vec<&sena_core::state::KnowledgeEntry> {
        entries.iter()
            .filter(|e| self.is_contextually_relevant(e, agent_state))
            .collect()
    }

    fn is_contextually_relevant(&self, entry: &KnowledgeEntry, state: &sena_core::state::AgentLocalState) -> bool {
        // Check if any conditions match current state
        for condition in &entry.applicable_conditions {
            if self.condition_matches(condition, state) {
                return true;
            }
        }
        false
    }

    fn condition_matches(&self, condition: &str, state: &sena_core::state::AgentLocalState) -> bool {
        if condition.contains("health") {
            if condition.contains("low") || condition.contains("critical") {
                return state.health_ratio() < 0.5;
            }
        }
        if condition.contains("hunger") {
            return state.hunger_ratio() < 0.5;
        }
        if condition.contains("threat") || condition.contains("hostile") {
            return state.active_threats.len() > 0;
        }
        if condition.contains("inventory") {
            if condition.contains("full") {
                return state.inventory.is_full();
            }
        }
        if condition.contains("night") {
            // Would check time
            return true;
        }
        if condition.contains("rain") || condition.contains("weather") {
            // Would check weather
            return true;
        }
        false
    }

    /// Episodic search - find similar experiences.
    pub fn episodic_search(
        &self,
        experiences: &[ExperienceRecord],
        query: &ExperienceQuery,
    ) -> Vec<&ExperienceRecord> {
        experiences.iter()
            .filter(|e| self.experience_matches(e, query))
            .collect()
    }

    fn experience_matches(&self, experience: &ExperienceRecord, query: &ExperienceQuery) -> bool {
        if let Some(event_type) = query.event_type {
            if experience.event_type != event_type {
                return false;
            }
        }

        if let Some(min_success) = query.min_success_rate {
            let success = if experience.outcome.success { 1.0 } else { 0.0 };
            if success < min_success {
                return false;
            }
        }

        if let Some(after) = query.after_time {
            if experience.timestamp < after {
                return false;
            }
        }

        if let Some(before) = query.before_time {
            if experience.timestamp > before {
                return false;
            }
        }

        if let Some(location) = query.near_location {
            if experience.context.agent_state.position.distance_to(&location) > query.radius.unwrap_or(100.0) {
                return false;
            }
        }

        true
    }

    /// Semantic search (placeholder for vector search).
    pub fn semantic_search(
        &self,
        entries: &[sena_core::state::KnowledgeEntry],
        query_embedding: &[f32],
        top_k: usize,
    ) -> Vec<&sena_core::state::KnowledgeEntry> {
        // In real implementation, would use vector similarity
        entries.iter().take(top_k).collect()
    }
}

/// Experience query.
#[derive(Debug, Clone)]
pub struct ExperienceQuery {
    pub event_type: Option<sena_core::event::ExperienceType>,
    pub min_success_rate: Option<f32>,
    pub after_time: Option<chrono::DateTime<chrono::Utc>>,
    pub before_time: Option<chrono::DateTime<chrono::Utc>>,
    pub near_location: Option<sena_core::event::WorldPosition>,
    pub radius: Option<f64>,
    pub agent_id: Option<sena_core::identity::AgentId>,
    pub group_id: Option<sena_core::identity::GroupId>,
}

/// Experience record.
#[derive(Debug, Clone)]
pub struct ExperienceRecord {
    pub experience_id: sena_core::identity::ExperienceId,
    pub agent_id: sena_core::identity::AgentId,
    pub group_id: Option<sena_core::identity::GroupId>,
    pub task_id: Option<sena_core::identity::TaskId>,
    pub event_type: sena_core::event::ExperienceType,
    pub context: sena_core::experience::record::RecordContext,
    pub actions: Vec<sena_core::experience::record::ActionRecord>,
    pub outcome: sena_core::event::ExperienceOutcome,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub provenance: sena_core::experience::record::ExperienceProvenance,
}

impl Default for KnowledgeSearch {
    fn default() -> Self {
        Self::new()
    }
}