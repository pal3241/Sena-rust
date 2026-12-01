//! Experience outcome evaluation.

use sena_core::identity::{ExperienceId, AgentId, TaskId, GroupId};
use sena_core::event::{ExperienceOutcome, ExperienceType};
use sena_core::error::CoreError;

/// Experience outcome evaluator.
pub struct OutcomeEvaluator {
    // Evaluates experience outcomes
}

impl OutcomeEvaluator {
    pub fn new() -> Self {
        Self {}
    }

    /// Evaluate experience outcome.
    pub fn evaluate(
        &self,
        experience: &ExperienceRecord,
    ) -> Result<EvaluationResult, CoreError> {
        let success = experience.outcome.success;
        let reward = experience.outcome.reward;
        let cost = experience.outcome.cost;
        let risk = experience.outcome.risk_realized;

        // Calculate overall score
        let score = (reward - cost - risk) / 3.0 + 0.5;
        let score = score.clamp(0.0, 1.0);

        // Determine outcome category
        let category = if success && score > 0.7 {
            OutcomeCategory::Excellent
        } else if success && score > 0.5 {
            OutcomeCategory::Good
        } else if success {
            OutcomeCategory::Acceptable
        } else if score > 0.3 {
            OutcomeCategory::PartialFailure
        } else {
            OutcomeCategory::Failure
        };

        // Generate lessons
        let lessons = self.generate_lessons(experience, &category);

        Ok(EvaluationResult {
            experience_id: experience.experience_id,
            category,
            score,
            success,
            reward,
            cost,
            risk_realized: risk,
            lessons,
            recommendations: self.generate_recommendations(experience, &category),
        })
    }

    fn generate_lessons(
        &self,
        experience: &ExperienceRecord,
        category: &OutcomeCategory,
    ) -> Vec<String> {
        let mut lessons = Vec::new();

        match category {
            OutcomeCategory::Excellent => {
                lessons.push("Strategy was highly effective".to_string());
                lessons.push("Conditions were optimal for this approach".to_string());
            }
            OutcomeCategory::Good => {
                lessons.push("Strategy worked well with minor issues".to_string());
            }
            OutcomeCategory::Acceptable => {
                lessons.push("Strategy worked but could be optimized".to_string());
            }
            OutcomeCategory::PartialFailure => {
                lessons.push("Strategy partially failed - review preconditions".to_string());
                if experience.context.agent_state.health_ratio() < 0.3 {
                    lessons.push("Low health was a contributing factor".to_string());
                }
            }
            OutcomeCategory::Failure => {
                lessons.push("Strategy failed - major reassessment needed".to_string());
                if experience.outcome.risk_realized > 0.7 {
                    lessons.push("High risk was realized - improve risk assessment".to_string());
                }
            }
        }

        // Add action-specific lessons
        for action in &experience.actions {
            if !action.result.success {
                lessons.push(format!("Action '{}' failed - review approach", action.action_type));
            }
        }

        lessons
    }

    fn generate_recommendations(
        &self,
        experience: &ExperienceRecord,
        category: &OutcomeCategory,
    ) -> Vec<String> {
        let mut recs = Vec::new();

        match category {
            OutcomeCategory::Excellent | OutcomeCategory::Good => {
                recs.push("Consider promoting this strategy to group/global memory".to_string());
                recs.push("Document successful conditions for replication".to_string());
            }
            OutcomeCategory::Acceptable => {
                recs.push("Optimize strategy for better efficiency".to_string());
            }
            OutcomeCategory::PartialFailure => {
                recs.push("Add preconditions to prevent execution in unfavorable conditions".to_string());
                recs.push("Improve risk assessment for similar scenarios".to_string());
            }
            OutcomeCategory::Failure => {
                recs.push("Significantly revise or replace this strategy".to_string());
                recs.push("Add safety checks to prevent recurrence".to_string());
            }
        }

        recs
    }
}

/// Evaluation result.
#[derive(Debug, Clone)]
pub struct EvaluationResult {
    pub experience_id: ExperienceId,
    pub category: OutcomeCategory,
    pub score: f32,
    pub success: bool,
    pub reward: f32,
    pub cost: f32,
    pub risk_realized: f32,
    pub lessons: Vec<String>,
    pub recommendations: Vec<String>,
}

/// Outcome category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutcomeCategory {
    Excellent,
    Good,
    Acceptable,
    PartialFailure,
    Failure,
}

impl Default for OutcomeEvaluator {
    fn default() -> Self {
        Self::new()
    }
}