//! Knowledge extraction from experiences.

use sena_core::identity::{ExperienceId, AgentId, GroupId};
use sena_core::event::{ExperienceType, ExperienceOutcome};
use sena_core::event::ExperienceRecord;
use sena_core::error::CoreError;

/// Knowledge extractor.
pub struct KnowledgeExtractor {
    // Extracts knowledge from experiences
}

impl KnowledgeExtractor {
    pub fn new() -> Self {
        Self {}
    }

    /// Extract knowledge from experiences.
    pub fn extract(
        &self,
        experiences: &[ExperienceRecord],
    ) -> Vec<KnowledgeCandidate> {
        let mut candidates = Vec::new();

        // Group experiences by type
        let mut by_type: std::collections::HashMap<sena_core::event::ExperienceType, Vec<&ExperienceRecord>> = std::collections::HashMap::new();
        for exp in experiences {
            by_type.entry(exp.event_type).or_default().push(exp);
        }

        // Extract from each type
        for (exp_type, exps) in by_type {
            if let Some(candidate) = self.extract_from_type(exp_type, &exps) {
                candidates.push(candidate);
            }
        }

        candidates
    }

    fn extract_from_type(
        &self,
        exp_type: sena_core::event::ExperienceType,
        experiences: &[&ExperienceRecord],
    ) -> Option<KnowledgeCandidate> {
        if experiences.len() < 2 {
            return None;
        }

        // Calculate success rate
        let successful = experiences.iter().filter(|e| e.outcome.success).count();
        let success_rate = successful as f32 / experiences.len() as f32;

        if success_rate < 0.5 {
            return None; // Not reliable enough
        }

        // Extract common conditions
        let conditions = self.extract_common_conditions(experiences);
        let limitations = self.extract_limitations(experiences);

        // Generate description
        let description = self.generate_description(exp_type, &conditions, success_rate);

        Some(KnowledgeCandidate {
            knowledge_id: sena_core::identity::KnowledgeId::new(),
            source_experiences: experiences.iter().map(|e| e.experience_id).collect(),
            description,
            applicable_conditions: conditions,
            expected_outcome: format!("Success rate: {:.0}%", success_rate * 100.0),
            known_limitations: limitations,
            confidence: success_rate,
            validation_requirements: vec![
                "Additional confirmations needed".to_string(),
                "Test in varied conditions".to_string(),
            ],
            extraction_method: format!("Pattern extraction from {:?}", exp_type),
            status: sena_core::event::KnowledgeStatus::Unverified,
            created_at: chrono::Utc::now(),
        })
    }

    fn extract_common_conditions(&self, experiences: &[&ExperienceRecord]) -> Vec<String> {
        let mut conditions = Vec::new();

        // Check health conditions
        let low_health = experiences.iter().filter(|e| e.context.agent_state.health_ratio() < 0.5).count();
        if low_health as f32 / experiences.len() as f32 > 0.5 {
            conditions.push("Low health conditions".to_string());
        }

        // Check hunger conditions
        let low_hunger = experiences.iter().filter(|e| e.context.agent_state.hunger_ratio() < 0.5).count();
        if low_hunger as f32 / experiences.len() as f32 > 0.5 {
            conditions.push("Low hunger conditions".to_string());
        }

        // Check threat conditions
        let threatened = experiences.iter().filter(|e| e.context.agent_state.active_threats.len() > 0).count();
        if threatened > 0 {
            conditions.push("Threats present".to_string());
        }

        conditions
    }

    fn extract_limitations(&self, experiences: &[&ExperienceRecord]) -> Vec<String> {
        let mut limitations = Vec::new();

        // Check if all experiences from same agent
        let agents: std::collections::HashSet<_> = experiences.iter().map(|e| e.agent_id).collect();
        if agents.len() == 1 {
            limitations.push("Single agent experience - may not generalize".to_string());
        }

        // Check if all experiences in same context
        let positions: Vec<_> = experiences.iter().map(|e| e.context.agent_state.position).collect();
        if positions.iter().all(|p| *p == positions[0]) {
            limitations.push("Single location - spatial generalization unknown".to_string());
        }

        limitations
    }

    fn generate_description(
        &self,
        exp_type: sena_core::event::ExperienceType,
        conditions: &[String],
        success_rate: f32,
    ) -> String {
        format!(
            "{:?} strategy effective ({:.0}% success) under conditions: {}",
            exp_type,
            success_rate * 100.0,
            conditions.join(", ")
        )
    }
}

/// Knowledge candidate.
#[derive(Debug, Clone)]
pub struct KnowledgeCandidate {
    pub knowledge_id: sena_core::identity::KnowledgeId,
    pub source_experiences: Vec<sena_core::identity::ExperienceId>,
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

impl Default for KnowledgeExtractor {
    fn default() -> Self {
        Self::new()
    }
}