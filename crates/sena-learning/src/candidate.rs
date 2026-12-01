//! Learning candidate generation.

use sena_core::identity::{StrategyId, AgentId, GroupId};
use sena_core::capability::Capability;
use sena_core::error::CoreError;

/// Learning candidate generator.
pub struct CandidateGenerator {
    // Generates strategy candidates from experiences
}

impl CandidateGenerator {
    pub fn new() -> Self {
        Self {}
    }

    /// Generate strategy candidate from successful experiences.
    pub fn generate_from_experiences(
        &self,
        experiences: &[ExperienceRecord],
        min_success_rate: f32,
    ) -> Option<StrategyCandidate> {
        // Filter successful experiences
        let successful: Vec<_> = experiences.iter()
            .filter(|e| e.outcome.success)
            .collect();

        if successful.len() < 3 {
            return None;
        }

        let success_rate = successful.len() as f32 / experiences.len() as f32;
        if success_rate < min_success_rate {
            return None;
        }

        // Extract common pattern
        let pattern = self.extract_pattern(&successful);
        
        Some(StrategyCandidate {
            strategy_id: sena_core::identity::StrategyId::new(),
            name: format!("Learned_{}", pattern.action_type),
            version: 1,
            description: pattern.description,
            conditions: pattern.conditions,
            required_capabilities: pattern.required_capabilities,
            required_resources: pattern.required_resources,
            expected_outcome: format!("Success rate: {:.0}%", success_rate * 100.0),
            failure_conditions: pattern.failure_conditions,
            risk_level: self.assess_risk(&successful),
            confidence: success_rate,
            validation_status: sena_core::state::StrategyValidationStatus::Untested,
            source_experiences: experiences.iter().map(|e| e.experience_id).collect(),
            created_at: chrono::Utc::now(),
        })
    }

    fn extract_pattern(&self, experiences: &[&ExperienceRecord]) -> StrategyPattern {
        // Extract common action sequence
        let mut action_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        
        for exp in experiences {
            for action in &exp.actions {
                *action_counts.entry(action.action_type.clone()).or_insert(0) += 1;
            }
        }

        let most_common = action_counts.into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(action, _)| action)
            .unwrap_or_default();

        // Extract common conditions
        let mut conditions = Vec::new();
        let mut failure_conditions = Vec::new();
        let mut required_capabilities = Vec::new();
        let mut required_resources = Vec::new();

        for exp in experiences {
            // Extract preconditions from context
            if exp.context.agent_state.health_ratio() < 0.5 {
                conditions.push("health_below_50%".to_string());
            }
            if exp.context.agent_state.hunger_ratio() < 0.5 {
                conditions.push("hunger_below_50%".to_string());
            }
            if exp.context.agent_state.active_threats.len() > 0 {
                conditions.push("threats_present".to_string());
            }
        }

        // Deduplicate
        conditions.sort();
        conditions.dedup();
        failure_conditions.sort();
        failure_conditions.dedup();
        required_capabilities.sort();
        required_capabilities.dedup();
        required_resources.sort();
        required_resources.dedup();

        StrategyPattern {
            action_type: most_common,
            description: format!("Learned strategy for {}", most_common),
            conditions,
            required_capabilities,
            required_resources,
            failure_conditions,
        }
    }

    fn assess_risk(&self, experiences: &[&ExperienceRecord]) -> sena_core::state::RiskLevel {
        let total = experiences.len();
        let risky = experiences.iter()
            .filter(|e| e.context.agent_state.health_ratio() < 0.3 || e.context.agent_state.active_threats.len() > 2)
            .count();

        let risk_ratio = risky as f32 / total as f32;

        if risk_ratio > 0.5 {
            sena_core::state::RiskLevel::Critical
        } else if risk_ratio > 0.3 {
            sena_core::state::RiskLevel::High
        } else if risk_ratio > 0.1 {
            sena_core::state::RiskLevel::Moderate
        } else if risk_ratio > 0.0 {
            sena_core::state::RiskLevel::Low
        } else {
            sena_core::state::RiskLevel::None
        }
    }
}

/// Strategy candidate.
#[derive(Debug, Clone)]
pub struct StrategyCandidate {
    pub strategy_id: sena_core::identity::StrategyId,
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
    pub source_experiences: Vec<sena_core::identity::ExperienceId>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Extracted strategy pattern.
#[derive(Debug, Clone)]
struct StrategyPattern {
    action_type: String,
    description: String,
    conditions: Vec<String>,
    required_capabilities: Vec<sena_core::capability::Capability>,
    required_resources: Vec<sena_core::event::ItemIdentifier>,
    failure_conditions: Vec<String>,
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

impl Default for CandidateGenerator {
    fn default() -> Self {
        Self::new()
    }
}