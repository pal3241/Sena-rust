//! Agent lifecycle management.

use sena_core::identity::{AgentStatus, AgentRole};
use sena_core::error::CoreError;

/// Agent lifecycle manager.
#[derive(Debug, Clone)]
pub struct AgentLifecycle {
    current_status: AgentStatus,
    current_role: AgentRole,
    status_history: Vec<StatusTransition>,
}

/// Status transition record.
#[derive(Debug, Clone)]
pub struct StatusTransition {
    pub from: AgentStatus,
    pub to: AgentStatus,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub reason: String,
}

impl AgentLifecycle {
    pub fn new() -> Self {
        Self {
            current_status: AgentStatus::Created,
            current_role: AgentRole::None,
            status_history: Vec::new(),
        }
    }

    pub fn current_status(&self) -> AgentStatus {
        self.current_status
    }

    pub fn current_role(&self) -> AgentRole {
        self.current_role
    }

    pub fn transition_to(&mut self, new_status: AgentStatus) -> Result<(), CoreError> {
        if !self.is_valid_transition(self.current_status, new_status) {
            return Err(CoreError::InvalidStateTransition {
                from: self.current_status,
                to: new_status,
            });
        }

        let transition = StatusTransition {
            from: self.current_status,
            to: new_status,
            timestamp: chrono::Utc::now(),
            reason: format!("Transition from {:?} to {:?}", self.current_status, new_status),
        };

        self.status_history.push(transition);
        self.current_status = new_status;

        Ok(())
    }

    pub fn set_role(&mut self, role: AgentRole) {
        self.current_role = role;
    }

    pub fn history(&self) -> &[StatusTransition] {
        &self.status_history
    }

    pub fn can_accept_task(&self) -> bool {
        matches!(
            self.current_status,
            AgentStatus::Active | AgentStatus::Connected
        )
    }

    pub fn is_operational(&self) -> bool {
        matches!(
            self.current_status,
            AgentStatus::Active | AgentStatus::Connected | AgentStatus::Working
        )
    }

    fn is_valid_transition(&self, from: AgentStatus, to: AgentStatus) -> bool {
        use AgentStatus::*;

        match (from, to) {
            // Initial transitions
            (Created, Initializing) => true,
            (Created, Failed) => true,

            (Initializing, Connecting) => true,
            (Initializing, Failed) => true,
            (Initializing, Stopped) => true,

            (Connecting, Connected) => true,
            (Connecting, Reconnecting) => true,
            (Connecting, Failed) => true,
            (Connecting, Stopped) => true,

            (Connected, Active) => true,
            (Connected, Suspended) => true,
            (Connected, Reconnecting) => true,
            (Connected, Stopping) => true,
            (Connected, Failed) => true,

            (Active, Suspended) => true,
            (Active, Stopping) => true,
            (Active, Reconnecting) => true,
            (Active, Failed) => true,
            (Active, Working) => true,
            (Active, Responding) => true,
            (Active, Recovering) => true,
            (Active, Combat) => true,
            (Active, Following) => true,
            (Active, Assisting) => true,
            (Active, HandoffPending) => true,
            (Active, Emergency) => true,

            (Working, Active) => true,
            (Working, Suspended) => true,
            (Working, Stopping) => true,
            (Working, Failed) => true,
            (Working, Recovering) => true,

            (Responding, Active) => true,
            (Responding, Suspended) => true,
            (Responding, Stopping) => true,
            (Responding, Failed) => true,

            (Recovering, Active) => true,
            (Recovering, Suspended) => true,
            (Recovering, Stopping) => true,
            (Recovering, Failed) => true,

            (Suspended, Active) => true,
            (Suspended, Reconnecting) => true,
            (Suspended, Stopping) => true,
            (Suspended, Failed) => true,

            (Reconnecting, Connecting) => true,
            (Reconnecting, Connected) => true,
            (Reconnecting, Failed) => true,
            (Reconnecting, Stopped) => true,

            (Stopping, Stopped) => true,
            (Stopping, Failed) => true,

            (Combat, Active) => true,
            (Combat, Suspended) => true,
            (Combat, Stopping) => true,
            (Combat, Failed) => true,
            (Combat, Recovering) => true,

            (Following, Active) => true,
            (Following, Suspended) => true,
            (Following, Stopping) => true,
            (Following, Failed) => true,

            (Assisting, Active) => true,
            (Assisting, Suspended) => true,
            (Assisting, Stopping) => true,
            (Assisting, Failed) => true,

            (HandoffPending, Active) => true,
            (HandoffPending, Suspended) => true,
            (HandoffPending, Stopping) => true,
            (HandoffPending, Failed) => true,

            (Emergency, Active) => true,
            (Emergency, Suspended) => true,
            (Emergency, Recovering) => true,
            (Emergency, Stopping) => true,
            (Emergency, Failed) => true,

            // Self transitions
            (s, t) if s == t => true,

            // Failed can go to Recovering or Stopped
            (Failed, Recovering) => true,
            (Failed, Stopped) => true,

            // Disabled is terminal
            (Disabled, _) => false,

            _ => false,
        }
    }
}

impl Default for AgentLifecycle {
    fn default() -> Self {
        Self::new()
    }
}