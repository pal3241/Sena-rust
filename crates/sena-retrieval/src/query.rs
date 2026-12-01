//! Retrieval query system.

use sena_core::identity::{AgentId, GroupId, KnowledgeId, StrategyId, ExperienceId};
use sena_core::event::MemoryLevel;
use sena_core::state::KnowledgeEntry;

/// Retrieval query builder.
pub struct RetrievalQuery {
    query_text: String,
    context: Option<RetrievalContext>,
    filters: RetrievalFilters,
    limit: usize,
    min_confidence: f32,
    min_trust: f32,
}

/// Retrieval context.
#[derive(Debug, Clone)]
pub struct RetrievalContext {
    pub current_task: Option<String>,
    pub current_location: sena_core::event::WorldPosition,
    pub agent_state: Option<sena_core::state::AgentLocalState>,
    pub group_state: Option<sena_core::state::GroupState>,
    pub time_pressure: bool,
}

/// Retrieval filters.
#[derive(Debug, Clone, Default)]
pub struct RetrievalFilters {
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub source_agents: Vec<sena_core::identity::AgentId>,
    pub source_groups: Vec<sena_core::identity::GroupId>,
    pub min_trust: f32,
    pub max_age_ms: Option<u64>,
    pub validation_status: Vec<sena_core::event::KnowledgeStatus>,
    pub memory_levels: Vec<sena_core::event::MemoryLevel>,
    pub required_capabilities: Vec<sena_core::capability::Capability>,
}

impl RetrievalQuery {
    pub fn new(query_text: String) -> Self {
        Self {
            query_text,
            context: None,
            filters: RetrievalFilters::default(),
            limit: 10,
            min_confidence: 0.0,
            min_trust: 0.0,
        }
    }

    pub fn with_context(mut self, context: RetrievalContext) -> Self {
        self.context = Some(context);
        self
    }

    pub fn with_filters(mut self, filters: RetrievalFilters) -> Self {
        self.filters = filters;
        self
    }

    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    pub fn with_min_confidence(mut self, min_confidence: f32) -> Self {
        self.min_confidence = min_confidence;
        self
    }

    pub fn with_min_trust(mut self, min_trust: f32) -> Self {
        self.min_trust = min_trust;
        self
    }
}

/// Query result.
#[derive(Debug, Clone)]
pub struct QueryResult {
    pub knowledge: Vec<KnowledgeEntry>,
    pub total_matches: usize,
    pub query_time_ms: u64,
}

impl RetrievalQuery {
    pub fn new(query_text: String) -> Self {
        Self {
            query_text,
            context: None,
            filters: RetrievalFilters::default(),
            limit: 10,
            min_confidence: 0.0,
            min_trust: 0.0,
        }
    }
}