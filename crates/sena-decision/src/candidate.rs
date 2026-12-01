//! Candidate action generation.

use std::collections::HashMap;
use sena_core::identity::{AgentId, TaskId, WorldPosition};
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use crate::pipeline::DecisionContext;

/// Candidate generator for creating action candidates.
pub struct CandidateGenerator {
    max_candidates: usize,
    generators: Vec<Box<dyn CandidateSource>>,
}

/// Candidate source trait.
pub trait CandidateSource: Send + Sync {
    fn name(&self) -> &str;
    fn generate(&self, context: &DecisionContext) -> Vec<ActionCandidate>;
}

/// Action candidate.
#[derive(Debug, Clone)]
pub struct ActionCandidate {
    pub action_id: String,
    pub action_type: String,
    pub description: String,
    pub preconditions: Vec<String>,
    pub expected_outcome: String,
    pub estimated_cost: f32,
    pub estimated_risk: f32,
    pub required_capabilities: Vec<Capability>,
    pub timeout_ms: u64,
    pub target: Option<String>,
    pub parameters: serde_json::Value,
    pub source: ActionSource,
}

/// Action source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionSource {
    BehaviorTree,
    UtilityAI,
    FSM,
    LLMPlanner,
    Reflex,
    Handoff,
    HelpRequest,
    Manual,
}

impl CandidateGenerator {
    pub fn new(max_candidates: usize) -> Self {
        let mut generator = Self {
            max_candidates,
            generators: Vec::new(),
        };

        // Register default generators
        generator.add_generator(Box::new(ReflexGenerator));
        generator.add_generator(Box::new(SurvivalGenerator));
        generator.add_generator(Box::new(TaskGenerator));
        generator.add_generator(Box::new(ExplorationGenerator));
        generator.add_generator(Box::new(SocialGenerator));

        generator
    }

    pub fn add_generator(&mut self, generator: Box<dyn CandidateSource>) {
        self.generators.push(generator);
    }

    pub async fn generate(&self, context: &DecisionContext) -> Result<Vec<ActionCandidate>, CoreError> {
        let mut all_candidates = Vec::new();

        for generator in &self.generators {
            let candidates = generator.generate(context);
            all_candidates.extend(candidates);
        }

        // Deduplicate by action_id
        let mut seen = HashMap::new();
        let mut unique = Vec::new();
        for candidate in all_candidates {
            if !seen.contains_key(&candidate.action_id) {
                seen.insert(candidate.action_id.clone(), true);
                unique.push(candidate);
            }
        }

        // Sort by estimated utility (rough)
        unique.sort_by(|a, b| {
            let utility_a = a.estimated_cost - a.estimated_risk;
            let utility_b = b.estimated_cost - b.estimated_risk;
            utility_b.partial_cmp(&utility_a).unwrap()
        });

        // Limit candidates
        unique.truncate(self.max_candidates);

        Ok(unique)
    }
}

/// Reflex action generator - emergency responses.
struct ReflexGenerator;

impl CandidateSource for ReflexGenerator {
    fn name(&self) -> &str { "reflex" }

    fn generate(&self, context: &DecisionContext) -> Vec<ActionCandidate> {
        let mut candidates = Vec::new();
        let state = &context.agent_state;

        // Emergency heal
        if state.health / state.max_health < 0.3 {
            candidates.push(ActionCandidate {
                action_id: "emergency_heal".to_string(),
                action_type: "heal".to_string(),
                description: "Emergency healing due to critical health".to_string(),
                preconditions: vec!["injured".to_string(), "has_healing".to_string()],
                expected_outcome: "Health restored".to_string(),
                estimated_cost: 0.1,
                estimated_risk: 0.05,
                required_capabilities: vec![sena_core::capability::Capability::ManageHealth],
                timeout_ms: 5000,
                target: None,
                parameters: serde_json::json!({"priority": "emergency"}),
                source: ActionSource::Reflex,
            });
        }

        // Emergency eat
        if state.hunger / state.max_hunger < 0.2 {
            candidates.push(ActionCandidate {
                action_id: "emergency_eat".to_string(),
                action_type: "eat_food".to_string(),
                description: "Emergency eating due to critical hunger".to_string(),
                preconditions: vec!["hungry".to_string(), "has_food".to_string()],
                expected_outcome: "Hunger restored".to_string(),
                estimated_cost: 0.1,
                estimated_risk: 0.0,
                required_capabilities: vec![sena_core::capability::Capability::ManageHunger],
                timeout_ms: 3000,
                target: None,
                parameters: serde_json::json!({"priority": "emergency"}),
                source: ActionSource::Reflex,
            });
        }

        // Emergency retreat
        if state.threat_level >= sena_core::state::ThreatLevel::Critical {
            candidates.push(ActionCandidate {
                action_id: "emergency_retreat".to_string(),
                action_type: "retreat".to_string(),
                description: "Emergency retreat from critical threat".to_string(),
                preconditions: vec!["threat_detected".to_string()],
                expected_outcome: "Moved to safety".to_string(),
                estimated_cost: 0.2,
                estimated_risk: 0.1,
                required_capabilities: vec![sena_core::capability::Capability::Walk, sena_core::capability::Capability::Pathfind],
                timeout_ms: 10000,
                target: None,
                parameters: serde_json::json!({"priority": "emergency"}),
                source: ActionSource::Reflex,
            });
        }

        candidates
    }
}

/// Survival action generator.
struct SurvivalGenerator;

impl CandidateSource for SurvivalGenerator {
    fn name(&self) -> &str { "survival" }

    fn generate(&self, context: &DecisionContext) -> Vec<ActionCandidate> {
        let mut candidates = Vec::new();
        let state = &context.agent_state;

        // Eat if hungry
        if state.hunger / state.max_hunger < 0.6 {
            candidates.push(ActionCandidate {
                action_id: "eat_food".to_string(),
                action_type: "eat_food".to_string(),
                description: "Eat food to restore hunger".to_string(),
                preconditions: vec!["hungry".to_string(), "has_food".to_string()],
                expected_outcome: "Hunger restored".to_string(),
                estimated_cost: 0.2,
                estimated_risk: 0.05,
                required_capabilities: vec![sena_core::capability::Capability::ManageHunger],
                timeout_ms: 5000,
                target: None,
                parameters: serde_json::json!({}),
                source: ActionSource::UtilityAI,
            });
        }

        // Heal if injured
        if state.health / state.max_health < 0.7 {
            candidates.push(ActionCandidate {
                action_id: "heal".to_string(),
                action_type: "heal".to_string(),
                description: "Heal to restore health".to_string(),
                preconditions: vec!["injured".to_string(), "has_healing".to_string()],
                expected_outcome: "Health restored".to_string(),
                estimated_cost: 0.3,
                estimated_risk: 0.1,
                required_capabilities: vec![sena_core::capability::Capability::ManageHealth],
                timeout_ms: 5000,
                target: None,
                parameters: serde_json::json!({}),
                source: ActionSource::UtilityAI,
            });
        }

        // Find shelter if exposed
        if state.active_threats.iter().any(|t| t.threat_level >= sena_core::state::ThreatLevel::Moderate) {
            candidates.push(ActionCandidate {
                action_id: "find_shelter".to_string(),
                action_type: "find_shelter".to_string(),
                description: "Find shelter from threats".to_string(),
                preconditions: vec!["exposed_to_danger".to_string()],
                expected_outcome: "Reached safety".to_string(),
                estimated_cost: 0.5,
                estimated_risk: 0.3,
                required_capabilities: vec![sena_core::capability::Capability::FindShelter, sena_core::capability::Capability::Pathfind],
                timeout_ms: 30000,
                target: None,
                parameters: serde_json::json!({}),
                source: ActionSource::UtilityAI,
            });
        }

        candidates
    }
}

/// Task action generator.
struct TaskGenerator;

impl CandidateSource for TaskGenerator {
    fn name(&self) -> &str { "task" }

    fn generate(&self, context: &DecisionContext) -> Vec<ActionCandidate> {
        let mut candidates = Vec::new();

        if let Some(task_id) = context.task_id {
            // Generate candidates based on task type
            // This would be more sophisticated in real implementation
            candidates.push(ActionCandidate {
                action_id: format!("continue_task_{}", task_id),
                action_type: "continue_task".to_string(),
                description: "Continue current task".to_string(),
                preconditions: vec!["has_active_task".to_string()],
                expected_outcome: "Task progress increased".to_string(),
                estimated_cost: 0.3,
                estimated_risk: 0.2,
                required_capabilities: vec![],
                timeout_ms: 60000,
                target: None,
                parameters: serde_json::json!({"task_id": task_id.to_string()}),
                source: ActionSource::UtilityAI,
            });
        }

        candidates
    }
}

/// Exploration action generator.
struct ExplorationGenerator;

impl CandidateSource for ExplorationGenerator {
    fn name(&self) -> &str { "exploration" }

    fn generate(&self, context: &DecisionContext) -> Vec<ActionCandidate> {
        let mut candidates = Vec::new();
        let state = &context.agent_state;

        // Only explore if no urgent tasks
        if state.current_task.is_none() && state.threat_level <= sena_core::state::ThreatLevel::Low {
            candidates.push(ActionCandidate {
                action_id: "explore_area".to_string(),
                action_type: "explore".to_string(),
                description: "Explore nearby area".to_string(),
                preconditions: vec!["no_active_task".to_string(), "safe_to_explore".to_string()],
                expected_outcome: "Discovered new areas/resources".to_string(),
                estimated_cost: 0.4,
                estimated_risk: 0.2,
                required_capabilities: vec![sena_core::capability::Capability::ExploreCaves, sena_core::capability::Capability::Pathfind],
                timeout_ms: 120000,
                target: None,
                parameters: serde_json::json!({}),
                source: ActionSource::UtilityAI,
            });
        }

        candidates
    }
}

/// Social action generator.
struct SocialGenerator;

impl CandidateSource for SocialGenerator {
    fn name(&self) -> &str { "social" }

    fn generate(&self, context: &DecisionContext) -> Vec<ActionCandidate> {
        let mut candidates = Vec::new();
        let state = &context.agent_state;

        // Request help if stuck
        if state.active_threats.iter().any(|t| t.threat_level >= sena_core::state::ThreatLevel::High) {
            candidates.push(ActionCandidate {
                action_id: "request_help".to_string(),
                action_type: "request_help".to_string(),
                description: "Request help from group members".to_string(),
                preconditions: vec!["in_group".to_string(), "need_assistance".to_string()],
                expected_outcome: "Assistance received".to_string(),
                estimated_cost: 0.1,
                estimated_risk: 0.05,
                required_capabilities: vec![sena_core::capability::Capability::CommunicateChat],
                timeout_ms: 5000,
                target: None,
                parameters: serde_json::json!({"help_type": "combat_support"}),
                source: ActionSource::HelpRequest,
            });
        }

        // Offer help if capable
        if !state.group_memberships.is_empty() && state.threat_level <= sena_core::state::ThreatLevel::Low {
            candidates.push(ActionCandidate {
                action_id: "offer_help".to_string(),
                action_type: "offer_help".to_string(),
                description: "Offer help to group members".to_string(),
                preconditions: vec!["in_group".to_string(), "has_capacity".to_string()],
                expected_outcome: "Group coordination improved".to_string(),
                estimated_cost: 0.2,
                estimated_risk: 0.1,
                required_capabilities: vec![sena_core::capability::Capability::CommunicateChat],
                timeout_ms: 5000,
                target: None,
                parameters: serde_json::json!({}),
                source: ActionSource::UtilityAI,
            });
        }

        candidates
    }
}