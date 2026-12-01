//! FSM machine implementation.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, AgentStatus, AgentRole};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use crate::states::AgentStateType;
use crate::transitions::{Transition, TransitionCondition};

/// FSM for agent state management.
pub struct FSM {
    states: HashMap<AgentId, AgentStateType>,
    transitions: Vec<Transition>,
    config: FSMConfig,
}

/// FSM configuration.
#[derive(Debug, Clone)]
pub struct FSMConfig {
    pub allowed_transitions: HashMap<AgentStatus, Vec<AgentStatus>>,
}

impl Default for FSMConfig {
    fn default() -> Self {
        let mut transitions = HashMap::new();
        transitions.insert(AgentStatus::Created, vec![AgentStatus::Initializing, AgentStatus::Failed]);
        transitions.insert(AgentStatus::Initializing, vec![AgentStatus::Connecting, AgentStatus::Failed, AgentStatus::Stopped]);
        transitions.insert(AgentStatus::Connecting, vec![AgentStatus::Connected, AgentStatus::Reconnecting, AgentStatus::Failed, AgentStatus::Stopped]);
        transitions.insert(AgentStatus::Connected, vec![AgentStatus::Active, AgentStatus::Suspended, AgentStatus::Reconnecting, AgentStatus::Stopping, AgentStatus::Failed]);
        transitions.insert(AgentStatus::Active, vec![AgentStatus::Working, AgentStatus::Responding, AgentStatus::Recovering, AgentStatus::Suspended, AgentStatus::Stopping, AgentStatus::Reconnecting, AgentStatus::Failed, AgentStatus::Combat, AgentStatus::Following, AgentStatus::Assisting, AgentStatus::HandoffPending, AgentStatus::Emergency]);
        transitions.insert(AgentStatus::Working, vec![AgentStatus::Active, AgentStatus::Suspended, AgentStatus::Stopping, AgentStatus::Failed, AgentStatus::Recovering]);
        transitions.insert(AgentStatus::Responding, vec![AgentStatus::Active, AgentStatus::Suspended, AgentStatus::Stopping, AgentStatus::Failed]);
        transitions.insert(AgentStatus::Recovering, vec![AgentStatus::Active, AgentStatus::Suspended, AgentStatus::Stopping, AgentStatus::Failed]);
        transitions.insert(AgentStatus::Suspended, vec![AgentStatus::Active, AgentStatus::Reconnecting, AgentStatus::Stopping, AgentStatus::Failed]);
        transitions.insert(AgentStatus::Reconnecting, vec![AgentStatus::Connecting, AgentStatus::Connected, AgentStatus::Failed, AgentStatus::Stopped]);
        transitions.insert(AgentStatus::Stopping, vec![AgentStatus::Stopped, AgentStatus::Failed]);
        transitions.insert(AgentStatus::Combat, vec![AgentStatus::Active, AgentStatus::Suspended, AgentStatus::Stopping, AgentStatus::Failed, AgentStatus::Recovering]);
        transitions.insert(AgentStatus::Following, vec![AgentStatus::Active, AgentStatus::Suspended, AgentStatus::Stopping, AgentStatus::Failed]);
        transitions.insert(AgentStatus::Assisting, vec![AgentStatus::Active, AgentStatus::Suspended, AgentStatus::Stopping, AgentStatus::Failed]);
        transitions.insert(AgentStatus::HandoffPending, vec![AgentStatus::Active, AgentStatus::Suspended, AgentStatus::Stopping, AgentStatus::Failed]);
        transitions.insert(AgentStatus::Emergency, vec![AgentStatus::Active, AgentStatus::Suspended, AgentStatus::Recovering, AgentStatus::Stopping, AgentStatus::Failed]);

        Self { allowed_transitions: transitions }
    }
}

impl FSM {
    pub fn new(config: FSMConfig) -> Self {
        Self {
            states: HashMap::new(),
            transitions: Vec::new(),
            config,
        }
    }

    /// Get current state for agent.
    pub fn get_state(&self, agent_id: &AgentId) -> Option<AgentStateType> {
        self.states.get(agent_id).cloned()
    }

    /// Set state for agent.
    pub fn set_state(&mut self, agent_id: AgentId, state: AgentStateType) {
        self.states.insert(agent_id, state);
    }

    /// Transition to new state.
    pub fn transition(&mut self, agent_id: AgentId, new_state: AgentStatus) -> Result<AgentStateType, CoreError> {
        let current = self.states.get(&agent_id)
            .map(|s| s.status)
            .unwrap_or(AgentStatus::Created);

        // Check if transition is allowed
        if let Some(allowed) = self.config.allowed_transitions.get(&current) {
            if !allowed.contains(&new_state) && current != new_state {
                return Err(CoreError::InvalidStateTransition { from: current, to: new_state });
            }
        }

        let mut state = self.states.get(&agent_id).cloned().unwrap_or_else(|| AgentStateType::new(agent_id));
        state.status = new_state;
        state.updated_at = chrono::Utc::now();

        self.states.insert(agent_id, state.clone());
        Ok(state)
    }

    /// Update FSM based on agent state.
    pub async fn update(&mut self, agent_id: AgentId, agent_state: &AgentLocalState) -> Result<(), CoreError> {
        let current_state = self.get_state(&agent_id)
            .unwrap_or_else(|| AgentStateType::new(agent_id));

        // Determine target state based on conditions
        let target_state = self.determine_state(agent_state, &current_state);

        if target_state != current_state.status {
            self.transition(agent_id, target_state)?;
        }

        Ok(())
    }

    fn determine_state(&self, agent_state: &AgentLocalState, current: &AgentStateType) -> AgentStatus {
        // Check emergency conditions first
        if agent_state.health <= 0.0 {
            return AgentStatus::Failed;
        }

        if agent_state.threat_level >= sena_core::state::ThreatLevel::Critical {
            return AgentStatus::Emergency;
        }

        // Check task state
        if agent_state.current_task.is_some() {
            if agent_state.threat_level >= sena_core::state::ThreatLevel::High {
                return AgentStatus::Combat;
            }
            return AgentStatus::Working;
        }

        // Check health/hunger
        if agent_state.is_critical_health() || agent_state.is_low_hunger() {
            return AgentStatus::Recovering;
        }

        // Default to active
        AgentStatus::Active
    }

    /// Add a custom transition.
    pub fn add_transition(&mut self, transition: Transition) {
        self.transitions.push(transition);
    }

    /// Get all states.
    pub fn all_states(&self) -> Vec<(AgentId, AgentStateType)> {
        self.states.iter().map(|(k, v)| (*k, v.clone())).collect()
    }
}

impl Default for FSM {
    fn default() -> Self {
        Self::new(FSMConfig::default())
    }
}