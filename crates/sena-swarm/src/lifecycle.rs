//! Swarm lifecycle management.

use sena_core::identity::{SwarmId, SwarmStatus};
use sena_core::error::CoreError;

/// Swarm lifecycle manager.
pub struct SwarmLifecycle {
    // Manages swarm state transitions
}

impl SwarmLifecycle {
    pub fn new() -> Self {
        Self {}
    }

    /// Check if transition is valid.
    pub fn can_transition(&self, from: SwarmStatus, to: SwarmStatus) -> bool {
        use SwarmStatus::*;

        match (from, to) {
            (Forming, Active) => true,
            (Forming, Disbanding) => true,
            (Active, Scaling) => true,
            (Active, Draining) => true,
            (Active, Disbanding) => true,
            (Scaling, Active) => true,
            (Scaling, Disbanding) => true,
            (Draining, Active) => true,
            (Draining, Disbanding) => true,
            (Disbanding, Disbanded) => true,
            (s, t) if s == t => true,
            _ => false,
        }
    }

    /// Get valid transitions from a state.
    pub fn valid_transitions(&self, from: SwarmStatus) -> Vec<SwarmStatus> {
        use SwarmStatus::*;

        match from {
            Forming => vec![Active, Disbanding, Forming],
            Active => vec![Scaling, Draining, Disbanding, Active],
            Scaling => vec![Active, Disbanding, Scaling],
            Draining => vec![Active, Disbanding, Draining],
            Disbanding => vec![Disbanded, Disbanding],
            Disbanded => vec![],
        }
    }

    /// Get next state for objective.
    pub fn next_state_for_objective(&self, current: SwarmStatus, has_objective: bool) -> SwarmStatus {
        match current {
            SwarmStatus::Forming if has_objective => SwarmStatus::Active,
            SwarmStatus::Active if !has_objective => SwarmStatus::Draining,
            SwarmStatus::Draining if !has_objective => SwarmStatus::Disbanding,
            _ => current,
        }
    }
}

impl Default for SwarmLifecycle {
    fn default() -> Self {
        Self::new()
    }
}