//! Knowledge provenance tracking.

use sena_core::identity::{KnowledgeId, ExperienceId, AgentId, GroupId};
use sena_core::event::KnowledgeStatus;
use serde::{Deserialize, Serialize};

/// Knowledge provenance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeProvenance {
    pub source_experiences: Vec<ExperienceId>,
    pub source_agents: Vec<AgentId>,
    pub source_groups: Vec<GroupId>,
    pub extraction_method: String,
    pub validation_evidence: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub validated_at: Option<chrono::DateTime<chrono::Utc>>,
    pub promoted_at: Option<chrono::DateTime<chrono::Utc>>,
    pub promoted_from: Option<sena_core::event::MemoryLevel>,
}

/// Provenance tracker.
pub struct ProvenanceTracker {
    // Tracks knowledge provenance
}

impl ProvenanceTracker {
    pub fn new() -> Self {
        Self {}
    }

    /// Create provenance for new knowledge.
    pub fn create_provenance(
        &self,
        knowledge_id: sena_core::identity::KnowledgeId,
        source_experiences: Vec<sena_core::identity::ExperienceId>,
        source_agents: Vec<sena_core::identity::AgentId>,
        source_groups: Vec<sena_core::identity::GroupId>,
        extraction_method: String,
    ) -> KnowledgeProvenance {
        KnowledgeProvenance {
            source_experiences,
            source_agents,
            source_groups,
            extraction_method,
            validation_evidence: Vec::new(),
            created_at: chrono::Utc::now(),
            validated_at: None,
            promoted_at: None,
            promoted_from: None,
        }
    }

    /// Add validation evidence.
    pub fn add_evidence(&self, provenance: &mut KnowledgeProvenance, evidence: String) {
        provenance.validation_evidence.push(evidence);
    }

    /// Mark as validated.
    pub fn mark_validated(&self, provenance: &mut KnowledgeProvenance) {
        provenance.validated_at = Some(chrono::Utc::now());
    }

    /// Mark as promoted.
    pub fn mark_promoted(&self, provenance: &mut KnowledgeProvenance, from_level: sena_core::event::MemoryLevel) {
        provenance.promoted_at = Some(chrono::Utc::now());
        provenance.promoted_from = Some(from_level);
    }

    /// Get provenance chain.
    pub fn get_chain(&self, provenance: &KnowledgeProvenance) -> ProvenanceChain {
        ProvenanceChain {
            knowledge_origin: provenance.source_experiences.first().copied(),
            agents_involved: provenance.source_agents.clone(),
            groups_involved: provenance.source_groups.clone(),
            extraction_method: provenance.extraction_method.clone(),
            validation_count: provenance.validation_evidence.len(),
            created_at: provenance.created_at,
            validated_at: provenance.validated_at,
            promoted_at: provenance.promoted_at,
            promoted_from: provenance.promoted_from,
        }
    }
}

/// Provenance chain.
#[derive(Debug, Clone)]
pub struct ProvenanceChain {
    pub knowledge_origin: Option<sena_core::identity::ExperienceId>,
    pub agents_involved: Vec<sena_core::identity::AgentId>,
    pub groups_involved: Vec<sena_core::identity::GroupId>,
    pub extraction_method: String,
    pub validation_count: usize,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub validated_at: Option<chrono::DateTime<chrono::Utc>>,
    pub promoted_at: Option<chrono::DateTime<chrono::Utc>>,
    pub promoted_from: Option<sena_core::event::MemoryLevel>,
}

impl Default for ProvenanceTracker {
    fn default() -> Self {
        Self::new()
    }
}