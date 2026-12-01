//! FSM transition definitions.

use sena_core::identity::{AgentId, AgentStatus};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use std::collections::HashMap;

/// Transition between states.
#[derive(Debug, Clone)]
pub struct Transition {
    pub from: AgentStatus,
    pub to: AgentStatus,
    pub condition: TransitionCondition,
    pub action: Option<TransitionAction>,
    pub priority: i32,
}

/// Transition condition.
#[derive(Debug, Clone)]
pub enum TransitionCondition {
    Always,
    HealthBelow(f32),
    HungerBelow(f32),
    ThreatLevelAbove(sena_core::state::ThreatLevel),
    TaskActive,
    TaskCompleted,
    InGroup,
    Custom(Box<dyn Fn(&AgentLocalState) -> bool + Send + Sync>),
}

/// Transition action.
#[derive(Debug, Clone)]
pub enum TransitionAction {
    Log(String),
    EmitEvent(String),
    CallFunction(Box<dyn Fn(&AgentLocalState) + Send + Sync>),
    None,
}

/// Transition evaluator.
pub struct TransitionEvaluator {
    transitions: Vec<Transition>,
}

impl TransitionEvaluator {
    pub fn new() -> Self {
        Self { transitions: Vec::new() }
    }

    pub fn add_transition(&mut self, transition: Transition) {
        self.transitions.push(transition);
    }

    /// Evaluate all transitions for current state.
    pub fn evaluate(&self, current: AgentStatus, state: &AgentLocalState) -> Vec<&Transition> {
        let mut matches = Vec::new();

        for transition in &self.transitions {
            if transition.from == current {
                if self.check_condition(&transition.condition, state) {
                    matches.push(transition);
                }
            }
        }

        // Sort by priority (highest first)
        matches.sort_by_key(|t| -t.priority);
        matches
    }

    fn check_condition(&self, condition: &TransitionCondition, state: &AgentLocalState) -> bool {
        match condition {
            TransitionCondition::Always => true,
            TransitionCondition::HealthBelow(threshold) => state.health / state.max_health < *threshold,
            TransitionCondition::HungerBelow(threshold) => state.hunger / state.max_hunger < *threshold,
            TransitionCondition::ThreatLevelAbove(level) => state.threat_level >= *level,
            TransitionCondition::TaskActive => state.current_task.is_some(),
            TransitionCondition::TaskCompleted => false, // Would need task status check
            TransitionCondition::InGroup => !state.group_memberships.is_empty(),
            TransitionCondition::Custom(func) => func(state),
        }
    }
}

impl Default for TransitionEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

/// Build standard transitions.
pub fn build_standard_transitions() -> Vec<Transition> {
    vec![
        // Emergency transitions
        Transition {
            from: AgentStatus::Active,
            to: AgentStatus::Emergency,
            condition: TransitionCondition::ThreatLevelAbove(sena_core::state::ThreatLevel::Critical),
            action: Some(TransitionAction::EmitEvent("emergency_triggered".to_string())),
            priority: 100,
        },
        Transition {
            from: AgentStatus::Working,
            to: AgentStatus::Emergency,
            condition: TransitionCondition::ThreatLevelAbove(sena_core::state::ThreatLevel::Critical),
            action: Some(TransitionAction::EmitEvent("emergency_triggered".to_string())),
            priority: 100,
        },

        // Health recovery
        Transition {
            from: AgentStatus::Active,
            to: AgentStatus::Recovering,
            condition: TransitionCondition::HealthBelow(0.3),
            action: Some(TransitionAction::EmitEvent("health_critical".to_string())),
            priority: 90,
        },
        Transition {
            from: AgentStatus::Working,
            to: AgentStatus::Recovering,
            condition: TransitionCondition::HealthBelow(0.3),
            action: Some(TransitionAction::EmitEvent("health_critical".to_string())),
            priority: 90,
        },

        // Hunger recovery
        Transition {
            from: AgentStatus::Active,
            to: AgentStatus::Recovering,
            condition: TransitionCondition::HungerBelow(0.3),
            action: Some(TransitionAction::EmitEvent("hunger_critical".to_string())),
            priority: 85,
        },

        // Combat state
        Transition {
            from: AgentStatus::Active,
            to: AgentStatus::Combat,
            condition: TransitionCondition::ThreatLevelAbove(sena_core::state::ThreatLevel::High),
            action: Some(TransitionAction::EmitEvent("combat_started".to_string())),
            priority: 80,
        },
        Transition {
            from: AgentStatus::Working,
            to: AgentStatus::Combat,
            condition: TransitionCondition::ThreatLevelAbove(sena_core::state::ThreatLevel::High),
            action: Some(TransitionAction::EmitEvent("combat_started".to_string())),
            priority: 80,
        },

        // Task transitions
        Transition {
            from: AgentStatus::Active,
            to: AgentStatus::Working,
            condition: TransitionCondition::TaskActive,
            action: Some(TransitionAction::EmitEvent("task_started".to_string())),
            priority: 50,
        },

        // Recovery to active
        Transition {
            from: AgentStatus::Recovering,
            to: AgentStatus::Active,
            condition: TransitionCondition::Always, // Would check health/hunger restored
            action: Some(TransitionAction::EmitEvent("recovered".to_string())),
            priority: 40,
        },

        // Combat to active
        Transition {
            from: AgentStatus::Combat,
            to: AgentStatus::Active,
            condition: TransitionCondition::Always, // Would check threat level lowered
            action: Some(TransitionAction::EmitEvent("combat_ended".to_string())),
            priority: 40,
        },
    ]
}