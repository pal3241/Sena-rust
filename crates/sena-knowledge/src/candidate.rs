//! Knowledge candidate creation and management.

use sena_core::identity::{KnowledgeId, ExperienceId, AgentId, GroupId};
use sena_core::event::KnowledgeStatus;
use sena_core::error::CoreError;

/// Knowledge candidate manager.
pub struct KnowledgeCandidateManager {
    // Manages knowledge candidates
}

impl KnowledgeCandidateManager {
    pub fn new() -> Self {
        Self {}
    }

    /// Create knowledge candidate from experiences.
    pub fn create_candidate(
        &self,
        source_experiences: Vec<ExperienceId>,
        description: String,
        applicable_conditions: Vec<String>,
        expected_outcome: String,
        known_limitations: Vec<String>,
        extraction_method: String,
    ) -> KnowledgeCandidate {
        KnowledgeCandidate {
            knowledge_id: sena_core::identity::KnowledgeId::new(),
            source_experiences,
            description,
            applicable_conditions,
            expected_outcome,
            known_limitations,
            confidence: self.calculate_initial_confidence(&source_experiences),
            validation_requirements: self.determine_requirements(&source_experiences),
            extraction_method,
            status: KnowledgeStatus::Unverified,
            created_at: chrono::Utc::now(),
        }
    }

    fn calculate_initial_confidence(&self, experiences: &[sena_core::identity::ExperienceId]) -> f32 {
        if experiences.is_empty() {
            return 0.1;
        }
        // More experiences = higher initial confidence
        (experiences.len() as f32 / 10.0).min(0.7)
    }

    fn determine_requirements(&self, experiences: &[sena_core::identity::ExperienceId]) -> Vec<String> {
        let mut reqs = Vec::new();
        reqs.push("At least 3 independent confirmations".to_string());
        reqs.push("Consistent outcomes across experiences".to_string());
        reqs.push("Context compatibility verification".to_string());
        if experiences.len() > 5 {
            reqs.push("Cross-agent validation".to_string());
        }
        reqs
    }

    /// Update candidate confidence.
    pub fn update_confidence(&self, candidate: &mut KnowledgeCandidate, new_evidence: f32) {
        candidate.confidence = (candidate.confidence + new_evidence).min(1.0);
    }

    /// Promote candidate to observed.
    pub fn promote_to_observed(&self, candidate: &mut KnowledgeCandidate) -> Result<(), sena_core::error::CoreError> {
        if candidate.status != sena_core::event::KnowledgeStatus::Unverified {
            return Err(sena_core::error::CoreError::InvalidInput {
                field: "status".to_string(),
                reason: "Candidate must be Unverified to promote to Observed".to_string(),
            });
        }
        candidate.status = sena_core::event::KnowledgeStatus::Observed;
        Ok(())
    }
}

/// Knowledge candidate.
#[derive(Debug, Clone)]
pub struct KnowledgeCandidate {
    pub knowledge_id: sena_core::identity::KnowledgeId,
    pub source_experiences: Vec<ExperienceId>,
    pub description: String,
    pub applicable_conditions: Vec<String>,
    pub expected_outcome: String,
    pub known_limitations: Vec<String>,
    pub confidence: f32,
    pub validation_requirements: Vec<String>,
    pub extraction_method: String,
    pub status: sena_core::event::KnowledgeStatus,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Default for KnowledgeCandidateManager {
    fn default() -> Self {
        Self::new()
    }
}