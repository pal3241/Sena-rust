//! Connection state machine and bounded exponential backoff.

use std::time::Duration;

use sena_core::{ClientError, ConnectionState};

/// Tracks the documented connection lifecycle and refuses illegal jumps.
#[derive(Debug, Clone)]
pub struct ConnectionManager {
    state: ConnectionState,
}

impl ConnectionManager {
    /// Delay before the first retry.
    pub const BASE_RETRY_DELAY: Duration = Duration::from_millis(250);
    /// Retries never wait longer than this.
    pub const MAX_RETRY_DELAY: Duration = Duration::from_secs(30);

    pub fn new() -> Self {
        Self {
            state: ConnectionState::Disconnected,
        }
    }

    pub fn state(&self) -> ConnectionState {
        self.state
    }

    pub fn transition(&mut self, next: ConnectionState) -> Result<(), ClientError> {
        if !self.state.can_transition_to(next) {
            return Err(ClientError::Internal(format!(
                "illegal connection transition: {:?} -> {:?}",
                self.state, next
            )));
        }
        self.state = next;
        Ok(())
    }

    /// Exponential backoff: 250 ms, 500 ms, 1 s, … capped at 30 s.
    pub fn next_retry_delay(attempt: u32) -> Duration {
        let exponent = attempt.min(7);
        let millis = Self::BASE_RETRY_DELAY.as_millis() as u64 * (1u64 << exponent);
        Duration::from_millis(millis).min(Self::MAX_RETRY_DELAY)
    }
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self::new()
    }
}
