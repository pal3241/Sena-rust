//! Dynamic swarm formation.

use std::collections::HashMap;
use sena_core::identity::{SwarmId, AgentId, GroupId, GroupType, Capability, CapabilityProfile};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;

/// Swarm formation manager.
pub struct SwarmFormation {
    config: FormationConfig,
}

/// Formation configuration.
#[derive(Debug, Clone)]
pub struct FormationConfig {
    pub min_agents: usize,
    pub max_agents: usize,
    pub capability_weights: HashMap<Capability, f32>,
    pub distance_weight: f32,
    pub health_weight: f32,
    pub experience_weight: f32,
}

impl Default for FormationConfig {
    fn default() -> Self {
        let mut weights = HashMap::new();
        weights.insert(sena_core::capability::Capability::MineStone, 1.0);
        weights.insert(sena_core::capability::Capability::ChopWood, 1.0);
        weights.insert(sena_core::capability::Capability::MeleeCombat, 2.0);
        weights.insert(sena_core::capability::Capability::Pathfind, 1.5);
        weights.insert(sena_core::capability::Capability::ManageHealth, 1.0);
        weights.insert(sena_core::capability::Capability::ManageHunger, 1.0);

        Self {
            min_agents: 2,
            max_agents: 8,
            capability_weights: weights,
            distance_weight: 1.0,
            health_weight: 1.0,
            experience_weight: 0.5,
        }
    }
}

/// Formation result.
#[derive(Debug, Clone)]
pub struct FormationResult {
    pub selected_agents: Vec<AgentId>,
    pub scores: Vec<AgentScore>,
    pub formation_time: std::time::Duration,
}

/// Agent score for formation.
#[derive(Debug, Clone)]
pub struct AgentScore {
    pub agent_id: AgentId,
    pub capability_score: f32,
    pub distance_score: f32,
    pub health_score: f32,
    pub experience_score: f32,
    pub total_score: f32,
}

impl SwarmFormation {
    pub fn new(config: FormationConfig) -> Self {
        Self { config }
    }

    /// Form a swarm from available agents.
    pub async fn form_swarm(
        &self,
        swarm_type: GroupType,
        available_agents: &HashMap<AgentId, AgentLocalState>,
        required_capabilities: &[Capability],
        target_location: Option<sena_core::event::WorldPosition>,
    ) -> Result<FormationResult, CoreError> {
        let start = std::time::Instant::now();
        let mut scores = Vec::new();

        for (agent_id, state) in available_agents {
            if !state.is_alive() {
                continue;
            }

            // Check minimum capabilities
            let mut has_required = true;
            for cap in required_capabilities {
                if !state.capabilities.has(cap) {
                    has_required = false;
                    break;
                }
            }
            if !has_required {
                continue;
            }

            let score = self.calculate_score(swarm_type, state, required_capabilities, target_location);
            scores.push(score);
        }

        // Sort by score descending
        scores.sort_by(|a, b| b.total_score.partial_cmp(&a.total_score).unwrap());

        // Select agents
        let selected_count = scores.len().min(self.config.max_agents).max(self.config.min_agents);
        let selected_agents = scores.iter().take(selected_count).map(|s| s.agent_id).collect();

        Ok(FormationResult {
            selected_agents,
            scores,
            formation_time: start.elapsed(),
        })
    }

    fn calculate_score(
        &self,
        swarm_type: GroupType,
        state: &AgentLocalState,
        required_capabilities: &[Capability],
        target_location: Option<sena_core::event::WorldPosition>,
    ) -> AgentScore {
        // Capability score
        let capability_score = self.capability_match_score(state, required_capabilities);

        // Distance score
        let distance_score = if let Some(target) = target_location {
            let distance = state.position.distance_to(&target);
            (1.0 / (1.0 + distance / 100.0)).min(1.0)
        } else {
            0.5
        };

        // Health score
        let health_score = state.health_ratio();

        // Experience score (simplified)
        let experience_score = 0.5; // Would use actual experience data

        let total_score = 
            capability_score * self.weight_for_type(swarm_type, "capability") +
            distance_score * self.config.distance_weight +
            health_score * self.config.health_weight +
            experience_score * self.config.experience_weight;

        AgentScore {
            agent_id: state.agent_id,
            capability_score,
            distance_score,
            health_score,
            experience_score,
            total_score,
        }
    }

    fn capability_match_score(&self, state: &AgentLocalState, required: &[Capability]) -> f32 {
        if required.is_empty() {
            return 0.5;
        }

        let mut score = 0.0;
        for cap in required {
            if state.capabilities.has(cap) {
                let weight = self.config.capability_weights.get(cap).copied().unwrap_or(1.0);
                score += weight;
            }
        }
        (score / required.len() as f32).min(1.0)
    }

    fn weight_for_type(&self, swarm_type: GroupType, factor: &str) -> f32 {
        match swarm_type {
            GroupType::Mining => {
                match factor {
                    "capability" => 2.0,
                    "distance" => 1.0,
                    "health" => 1.0,
                    _ => 1.0,
                }
            }
            GroupType::Combat => {
                match factor {
                    "capability" => 2.5,
                    "distance" => 0.5,
                    "health" => 1.5,
                    _ => 1.0,
                }
            }
            GroupType::Exploration => {
                match factor {
                    "capability" => 1.0,
                    "distance" => 1.5,
                    "health" => 0.8,
                    _ => 1.0,
                }
            }
            _ => 1.0,
        }
    }
}