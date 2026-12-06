//! A deterministic in-memory client adapter for tests.

use std::sync::Mutex;

use chrono::Utc;
use sena_core::{
    ClientCommand, ClientCommandResult, ClientConfig, ClientError, ConnectionInfo, ConnectionState,
    MinecraftClientAdapter, WorldObservation,
};

use crate::observation::ObservationCache;

/// Records every command it is given; never touches the network.
#[derive(Debug)]
pub struct MockClientAdapter {
    state: Mutex<ConnectionState>,
    commands: Mutex<Vec<ClientCommand>>,
    cache: ObservationCache,
}

impl MockClientAdapter {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(ConnectionState::Disconnected),
            commands: Mutex::new(Vec::new()),
            cache: ObservationCache::new(),
        }
    }

    pub fn recorded_commands(&self) -> Vec<ClientCommand> {
        self.commands
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub fn clear_commands(&self) {
        self.commands
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clear();
    }

    fn state(&self) -> ConnectionState {
        *self.state.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn set_state(&self, state: ConnectionState) {
        *self.state.lock().unwrap_or_else(|error| error.into_inner()) = state;
    }
}

impl Default for MockClientAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl MinecraftClientAdapter for MockClientAdapter {
    async fn connect(&self, config: &ClientConfig) -> Result<ConnectionInfo, ClientError> {
        if !matches!(
            self.state(),
            ConnectionState::Disconnected | ConnectionState::Failed
        ) {
            return Err(ClientError::Internal(format!(
                "cannot connect while {:?}",
                self.state()
            )));
        }

        self.set_state(ConnectionState::Ready);
        Ok(ConnectionInfo {
            server_address: config.server_address.clone(),
            username: config.username.clone(),
            connected_at: Utc::now(),
        })
    }

    async fn disconnect(&self) -> Result<(), ClientError> {
        self.set_state(ConnectionState::Disconnected);
        Ok(())
    }

    async fn observe(&self) -> Result<WorldObservation, ClientError> {
        if !self.state().is_ready() {
            return Err(ClientError::NotConnected);
        }

        self.cache.store(WorldObservation::empty());
        Ok(self.cache.snapshot())
    }

    async fn execute(&self, command: ClientCommand) -> Result<ClientCommandResult, ClientError> {
        if !self.state().is_ready() {
            return Err(ClientError::NotConnected);
        }

        let description = format!("{command:?}");
        self.commands
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .push(command);
        Ok(ClientCommandResult::success(description))
    }

    fn connection_state(&self) -> ConnectionState {
        self.state()
    }
}
