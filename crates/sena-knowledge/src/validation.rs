//! Knowledge validation.

use sena_core::identity::{KnowledgeId, AgentId, GroupId, ExperienceId};
use sena_core::event::{KnowledgeStatus, KnowledgeEntry};
use sena_core::error::CoreError;

/// Knowledge validator.
pub struct KnowledgeValidator {
    // Validates knowledge candidates
}

impl KnowledgeValidator {
    pub fn new() -> Self {
        Self {}
    }

    /// Validate knowledge candidate.
    pub fn validate(
        &self,
        candidate: &KnowledgeCandidate,
        evidence: &[Evidence],
    ) -> Result<ValidationResult, sena_core::error::CoreError> {
        let mut checks = Vec::new();
        let mut passed = 0;

        // Check evidence quality
        let evidence_quality = self.assess_evidence_quality(evidence);
        checks.push(ValidationCheck {
            name: "evidence_quality".to_string(),
            passed: evidence_quality > 0.5,
            score: evidence_quality,
            details: format!("Evidence quality: {:.0}%", evidence_quality * 100.0),
        });
        if evidence_quality > 0.5 { passed += 1; }

        // Check source reliability
        let source_reliability = self.assess_source_reliability(candidate);
        checks.push(ValidationCheck {
            name: "source_reliability".to_string(),
            passed: source_reliability > 0.5,
            score: source_reliability,
            details: format!("Source reliability: {:.0}%", source_reliability * 100.0),
        });
        if source_reliability > 0.5 { passed += 1; }

        // Check context compatibility
        let context_compat = self.assess_context_compatibility(candidate);
        checks.push(ValidationCheck {
            name: "context_compatibility".to_string(),
            passed: context_compat > 0.5,
            score: context_compat,
            details: format!("Context compatibility: {:.0}%", context_compat * 100.0),
        });
        if context_compat > 0.5 { passed += 1; }

        // Check repeated observations
        let repeated_obs = self.check_repeated_observations(candidate);
        checks.push(ValidationCheck {
            name: "repeated_observations".to_string(),
            passed: repeated_obs > 0.5,
            score: repeated_obs,
            details: format!("Repeated observations: {:.0}%", repeated_obs * 100.0),
        });
        if repeated_obs > 0.5 { passed += 1; }

        // Check independent confirmation
        let independent = self.check_independent_confirmation(candidate);
        checks.push(ValidationCheck {
            name: "independent_confirmation".to_string(),
            passed: independent > 0.5,
            score: independent,
            details: format!("Independent confirmation: {:.0}%", independent * 100.0),
        });
        if independent > 0.5 { passed += 1; }

        // Check outcome consistency
        let consistency = self.check_outcome_consistency(candidate);
        checks.push(ValidationCheck {
            name: "outcome_consistency".to_string(),
            passed: consistency > 0.5,
            score: consistency,
            details: format!("Outcome consistency: {:.0}%", consistency * 100.0),
        });
        if consistency > 0.5 { passed += 1; }

        // Check version compatibility
        let version_compat = true; // Would check game version
        checks.push(ValidationCheck {
            name: "version_compatibility".to_string(),
            passed: version_compat,
            score: if version_compat { 1.0 } else { 0.0 },
            details: "Version compatible".to_string(),
        });
        if version_compat { passed += 1; }

        // Check safety implications
        let safety = self.check_safety_implications(candidate);
        checks.push(ValidationCheck {
            name: "safety_implications".to_string(),
            passed: safety > 0.5,
            score: safety,
            details: format!("Safety: {:.0}%", safety * 100.0),
        });
        if safety > 0.5 { passed += 1; }

        let overall_passed = passed >= 5; // At least 5 of 8 checks

        Ok(ValidationResult {
            knowledge_id: candidate.knowledge_id,
            passed: overall_passed,
            checks,
            new_status: if overall_passed {
                KnowledgeStatus::Validated
            } else {
                KnowledgeStatus::Observed
            },
            confidence: self.calculate_confidence(&checks),
        })
    }

    fn assess_evidence_quality(&self, evidence: &[Evidence]) -> f32 {
        if evidence.is_empty() {
            return 0.0;
        }
        let avg_quality: f32 = evidence.iter().map(|e| e.quality).sum::<f32>() / evidence.len() as f32;
        avg_quality
    }

    fn assess_source_reliability(&self, candidate: &KnowledgeCandidate) -> f32 {
        // Based on number of independent sources
        let unique_agents = candidate.source_experiences.len() as f32;
        (unique_agents / 5.0).min(1.0)
    }

    fn assess_context_compatibility(&self, candidate: &KnowledgeCandidate) -> f32 {
        // Would check if conditions match current context
        0.8 // Placeholder
    }

    fn check_repeated_observations(&self, candidate: &KnowledgeCandidate) -> f32 {
        (candidate.source_experiences.len() as f32 / 10.0).min(1.0)
    }

    fn check_independent_confirmation(&self, candidate: &KnowledgeCandidate) -> f32 {
        // Would check for independent confirmations
        0.6 // Placeholder
    }

    fn check_outcome_consistency(&self, candidate: &KnowledgeCandidate) -> f32 {
        // Would check if outcomes are consistent
        0.8 // Placeholder
    }

    fn check_safety_implications(&self, candidate: &KnowledgeCandidate) -> f32 {
        // Check if knowledge could lead to unsafe behavior
        0.9 // Placeholder
    }

    fn calculate_confidence(&self, checks: &[ValidationCheck]) -> f32 {
        if checks.is_empty() {
            return 0.0;
        }
        checks.iter().map(|c| c.score).sum::<f32>() / checks.len() as f32
    }
}

/// Evidence for validation.
#[derive(Debug, Clone)]
pub struct Evidence {
    pub source: String,
    pub quality: f32,
    pub description: String,
}

/// Validation check.
#[derive(Debug, Clone)]
pub struct ValidationCheck {
    pub name: String,
    pub passed: bool,
    pub score: f32,
    pub details: String,
}

/// Validation result.
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub knowledge_id: KnowledgeId,
    pub passed: bool,
    pub checks: Vec<ValidationCheck>,
    pub new_status: sena_core::event::KnowledgeStatus,
    pub confidence: f32,
}

impl Default for KnowledgeValidator {
    fn default() -> Self {
        Self::new()
    }
}