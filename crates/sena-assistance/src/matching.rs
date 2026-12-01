//! Assistance matching for finding best helpers.

use sena_core::identity::{HelpRequestId, AgentId, GroupId, Capability};
use sena_core::event::{HelpType, Urgency, WorldPosition};
use sena_core::state::AgentLocalState;
use sena_core::capability::CapabilityProfile;

/// Assistance matcher for finding best helpers.
pub struct AssistanceMatcher {
    // Matches help requests to helpers
}

impl AssistanceMatcher {
    pub fn new() -> Self {
        Self {}
    }

    /// Find best helpers for a request.
    pub fn find_helpers(
        &self,
        request: &sena_core::event::HelpRequest,
        available_agents: &std::collections::HashMap<AgentId, AgentLocalState>,
        exclude: &[AgentId],
    ) -> Vec<HelperMatch> {
        let mut matches = Vec::new();

        for (agent_id, state) in available_agents {
            if exclude.contains(agent_id) || *agent_id == request.requester {
                continue;
            }

            if !state.is_alive() {
                continue;
            }

            // Check capabilities
            let capability_match = self.capability_match(state, &request.required_capabilities);
            if capability_match < 0.3 {
                continue;
            }

            // Calculate distance
            let distance = state.position.distance_to(&request.location);
            if distance > 500.0 {
                continue; // Too far
            }

            // Calculate urgency factor
            let urgency_factor = match request.urgency {
                Urgency::Emergency => 1.5,
                Urgency::Critical => 1.3,
                Urgency::High => 1.1,
                Urgency::Normal => 1.0,
                Urgency::Low => 0.8,
            };

            let match_score = capability_match * urgency_factor / (1.0 + distance / 100.0);

            matches.push(HelperMatch {
                agent_id: *agent_id,
                capability_match,
                distance,
                match_score,
                estimated_arrival_time: distance / 4.3, // Walking speed
                health_ratio: state.health_ratio(),
            });
        }

        // Sort by match score
        matches.sort_by(|a, b| b.match_score.partial_cmp(&a.match_score).unwrap());

        matches
    }

    fn capability_match(&self, state: &AgentLocalState, required: &[Capability]) -> f32 {
        if required.is_empty() {
            return 1.0;
        }

        let matched = required.iter().filter(|c| state.capabilities.has(c)).count();
        matched as f32 / required.len() as f32
    }
}

/// Helper match result.
#[derive(Debug, Clone)]
pub struct HelperMatch {
    pub agent_id: AgentId,
    pub capability_match: f32,
    pub distance: f64,
    pub match_score: f32,
    pub estimated_arrival_time: f64,
    pub health_ratio: f32,
}

impl Default for AssistanceMatcher {
    fn default() -> Self {
        Self::new()
    }
}