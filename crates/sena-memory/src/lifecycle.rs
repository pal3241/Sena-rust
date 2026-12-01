//! Memory lifecycle management.

use sena_core::identity::{ExperienceId, KnowledgeId, StrategyId};
use sena_core::event::{KnowledgeStatus, MemoryLevel};
use sena_core::error::CoreError;

/// Memory lifecycle manager.
pub struct MemoryLifecycle {
    // Manages memory entry lifecycles
}

impl MemoryLifecycle {
    pub fn new() -> Self {
        Self {}
    }

    /// Knowledge lifecycle transitions.
    pub fn can_transition_knowledge(&self, from: KnowledgeStatus, to: KnowledgeStatus) -> bool {
        use KnowledgeStatus::*;

        match (from, to) {
            (Unverified, Observed) => true,
            (Unverified, Quarantined) => true,
            (Observed, Validated) => true,
            (Observed, Quarantined) => true,
            (Validated, Trusted) => true,
            (Validated, Deprecated) => true,
            (Validated, Quarantined) => true,
            (Trusted, Deprecated) => true,
            (Trusted, Revoked) => true,
            (Trusted, Quarantined) => true,
            (Deprecated, Revoked) => true,
            (Quarantined, Observed) => true,
            (Quarantined, Revoked) => true,
            (Revoked, _) => false, // Terminal
            (s, t) if s == t => true,
            _ => false,
        }
    }

    /// Knowledge lifecycle.
    pub fn knowledge_lifecycle(&self, status: KnowledgeStatus) -> &'static str {
        use KnowledgeStatus::*;
        match status {
            Unverified => "New knowledge awaiting verification",
            Observed => "Knowledge observed but not fully validated",
            Validated => "Knowledge validated with evidence",
            Trusted => "Trusted knowledge with strong evidence",
            Deprecated => "Knowledge outdated but not harmful",
            Revoked => "Knowledge proven incorrect or harmful",
            Quarantined => "Knowledge under investigation",
        }
    }

    /// Experience lifecycle.
    pub fn experience_lifecycle(&self, experience_type: sena_core::event::ExperienceType) -> &'static str {
        use sena_core::event::ExperienceType::*;
        match experience_type {
            Perception => "Raw perception data",
            ActionExecution => "Action and its outcome",
            Combat => "Combat encounter",
            Navigation => "Navigation event",
            InventoryChange => "Inventory modification",
            PlayerInteraction => "Interaction with player",
            GroupEvent => "Group coordination event",
            TaskResult => "Task completion or failure",
            Death => "Agent death event",
            WorldDiscovery => "New world feature discovered",
            Custom(_) => "Custom experience type",
        }
    }

    /// Strategy lifecycle.
    pub fn strategy_lifecycle(&self, status: sena_core::state::StrategyValidationStatus) -> &'static str {
        use sena_core::state::StrategyValidationStatus::*;
        match status {
            Untested => "Strategy created but not tested",
            Testing => "Strategy undergoing evaluation",
            Validated => "Strategy passed testing",
            Approved => "Strategy approved for use",
            Deprecated => "Strategy outdated",
            Rejected => "Strategy failed validation",
        }
    }
}

impl Default for MemoryLifecycle {
    fn default() -> Self {
        Self::new()
    }
}