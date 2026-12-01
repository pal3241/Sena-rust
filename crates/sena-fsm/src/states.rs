//! FSM state definitions.

use sena_core::identity::{AgentId, AgentStatus, AgentRole};
use chrono::{DateTime, Utc};

/// Agent state type for FSM.
#[derive(Debug, Clone)]
pub struct AgentStateType {
    pub agent_id: AgentId,
    pub status: AgentStatus,
    pub role: AgentRole,
    pub entered_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub metadata: std::collections::HashMap<String, String>,
}

impl AgentStateType {
    pub fn new(agent_id: AgentId) -> Self {
        let now = Utc::now();
        Self {
            agent_id,
            status: AgentStatus::Created,
            role: AgentRole::None,
            entered_at: now,
            updated_at: now,
            metadata: std::collections::HashMap::new(),
        }
    }

    pub fn with_status(mut self, status: AgentStatus) -> Self {
        self.status = status;
        self.entered_at = Utc::now();
        self
    }

    pub fn with_role(mut self, role: AgentRole) -> Self {
        self.role = role;
        self
    }

    pub fn set_metadata(&mut self, key: String, value: String) {
        self.metadata.insert(key, value);
    }

    pub fn get_metadata(&self, key: &str) -> Option<&String> {
        self.metadata.get(key)
    }

    pub fn time_in_state(&self) -> chrono::Duration {
        Utc::now() - self.entered_at
    }
}

/// State categories for grouping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateCategory {
    Lifecycle,
    Operational,
    Emergency,
    Social,
    Transitional,
}

impl AgentStatus {
    pub fn category(&self) -> StateCategory {
        match self {
            AgentStatus::Created | AgentStatus::Initializing | AgentStatus::Connecting
                | AgentStatus::Connected | AgentStatus::Stopping | AgentStatus::Stopped
                => StateCategory::Lifecycle,
            AgentStatus::Active | AgentStatus::Working | AgentStatus::Combat
                | AgentStatus::Following | AgentStatus::Assisting
                => StateCategory::Operational,
            AgentStatus::Emergency | AgentStatus::Failed | AgentStatus::Recovering
                => StateCategory::Emergency,
            AgentStatus::HandoffPending
                => StateCategory::Social,
            AgentStatus::Suspended | AgentStatus::Reconnecting | AgentStatus::Disabled
                => StateCategory::Transitional,
        }
    }

    pub fn is_operational(&self) -> bool {
        matches!(self.category(), StateCategory::Operational)
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self, AgentStatus::Stopped | AgentStatus::Failed | AgentStatus::Disabled)
    }
}