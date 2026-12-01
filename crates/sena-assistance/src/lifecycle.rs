//! Assistance lifecycle management.

use sena_core::identity::{HelpRequestId, AgentId};
use sena_core::event::HelpStatus;
use sena_core::error::CoreError;

/// Assistance lifecycle manager.
pub struct AssistanceLifecycle {
    // Manages help request lifecycle
}

impl AssistanceLifecycle {
    pub fn new() -> Self {
        Self {}
    }

    /// Transition help request status.
    pub fn transition(
        &self,
        current: HelpStatus,
        next: HelpStatus,
    ) -> Result<(), CoreError> {
        use HelpStatus::*;

        let valid = match (current, next) {
            (Created, Broadcast) => true,
            (Created, Cancelled) => true,
            (Created, Expired) => true,
            (Broadcast, Accepted) => true,
            (Broadcast, Rejected) => true,
            (Broadcast, Expired) => true,
            (Broadcast, Cancelled) => true,
            (Accepted, InProgress) => true,
            (Accepted, Rejected) => true,
            (Accepted, Cancelled) => true,
            (InProgress, Completed) => true,
            (InProgress, Failed) => true,
            (InProgress, Cancelled) => true,
            _ => false,
        };

        if valid {
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "status".to_string(),
                reason: format!("Invalid transition from {:?} to {:?}", current, next),
            })
        }
    }

    /// Get valid next statuses.
    pub fn valid_next(&self, current: HelpStatus) -> Vec<HelpStatus> {
        use HelpStatus::*;

        match current {
            Created => vec![Broadcast, Cancelled, Expired],
            Broadcast => vec![Accepted, Rejected, Expired, Cancelled],
            Accepted => vec![InProgress, Rejected, Cancelled],
            InProgress => vec![Completed, Failed, Cancelled],
            Completed | Failed | Rejected | Expired | Cancelled => vec![],
        }
    }

    /// Check if status is terminal.
    pub fn is_terminal(&self, status: HelpStatus) -> bool {
        matches!(status, Completed | Failed | Rejected | Expired | Cancelled)
    }

    /// Check if request is active.
    pub fn is_active(&self, status: HelpStatus) -> bool {
        matches!(status, Created | Broadcast | Accepted | InProgress)
    }
}

impl Default for AssistanceLifecycle {
    fn default() -> Self {
        Self::new()
    }
}