//! Azalea-backed `MinecraftClientAdapter`.
//!
//! The Azalea client runs in its own task; this adapter owns the state
//! machine and the handle used to disconnect. Commands and observations are
//! added in the next task.

use std::sync::{Arc, Mutex as StdMutex};
use std::thread::JoinHandle as ThreadHandle;
use std::time::Duration;

use azalea::prelude::*;
use chrono::Utc;
use sena_core::{
    AuthType, ClientCommand, ClientCommandResult, ClientConfig, ClientError, ConnectionInfo,
    ConnectionState, MinecraftClientAdapter, WorldObservation,
};
use tokio::sync::watch;

use crate::command::execute_on_client;
use crate::connection::ConnectionManager;
use crate::observation::{observe_client, ObservationCache};

#[derive(Debug, Clone, PartialEq, Eq)]
struct ConnectionStatus {
    state: ConnectionState,
    error: Option<String>,
}

impl ConnectionStatus {
    fn new(state: ConnectionState) -> Self {
        Self { state, error: None }
    }
}

/// State handed to the Azalea event handler.
#[derive(Clone, Default, Component)]
struct HandlerState {
    slot: Option<Arc<StdMutex<Option<Client>>>>,
    status: Option<watch::Sender<ConnectionStatus>>,
}

impl HandlerState {
    fn send(&self, state: ConnectionState, error: Option<String>) {
        if let Some(status) = &self.status {
            let _ = status.send(ConnectionStatus { state, error });
        }
    }
}

async fn handle(client: Client, event: Event, state: HandlerState) {
    match event {
        Event::Init => {
            if let Some(slot) = &state.slot {
                let mut slot = slot.lock().unwrap_or_else(|error| error.into_inner());
                *slot = Some(client.clone());
            }
            state.send(ConnectionState::Connecting, None);
        }
        Event::Login => state.send(ConnectionState::Authenticating, None),
        Event::Spawn => {
            if let Some(slot) = &state.slot {
                let mut slot = slot.lock().unwrap_or_else(|error| error.into_inner());
                *slot = Some(client.clone());
            }
            state.send(ConnectionState::Ready, None);
        }
        Event::Disconnect(reason) => {
            state.send(ConnectionState::Disconnected, reason.map(|r| r.to_string()));
        }
        Event::ConnectionFailed(error) => {
            state.send(ConnectionState::Failed, Some(error.to_string()));
        }
        _ => {}
    }
}

/// The real Minecraft client adapter. Azalea is an implementation detail.
pub struct AzaleaClientAdapter {
    manager: Arc<StdMutex<ConnectionManager>>,
    client: Arc<StdMutex<Option<Client>>>,
    /// Azalea's client future is `!Send` (it uses a `LocalSet`), so it runs on
    /// a dedicated thread. This sender asks that thread to stop.
    stop: StdMutex<Option<tokio::sync::oneshot::Sender<()>>>,
    thread: StdMutex<Option<ThreadHandle<()>>>,
    cache: ObservationCache,
}

impl AzaleaClientAdapter {
    pub fn new() -> Self {
        Self {
            manager: Arc::new(StdMutex::new(ConnectionManager::new())),
            client: Arc::new(StdMutex::new(None)),
            stop: StdMutex::new(None),
            thread: StdMutex::new(None),
            cache: ObservationCache::new(),
        }
    }

    fn client_handle(&self) -> Result<Client, ClientError> {
        if self.connection_state() != ConnectionState::Ready {
            return Err(ClientError::NotConnected);
        }
        self.client
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
            .ok_or(ClientError::NotConnected)
    }

    fn manager(&self) -> std::sync::MutexGuard<'_, ConnectionManager> {
        self.manager
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    fn stop_task(&self) {
        if let Some(stop) = self
            .stop
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .take()
        {
            let _ = stop.send(());
        }
        let client = self
            .client
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .take();
        if let Some(client) = client {
            client.disconnect();
            client.exit();
        }
        // Detach the worker; it exits once the stop signal or `exit` is seen.
        let _ = self
            .thread
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .take();
    }

    /// Walk the documented path to `Ready`, skipping states already reached.
    fn advance_to_ready(&self) -> Result<(), ClientError> {
        let mut manager = self.manager();
        for next in [
            ConnectionState::Authenticating,
            ConnectionState::JoiningWorld,
            ConnectionState::Synchronizing,
            ConnectionState::Ready,
        ] {
            if manager.state() == next {
                continue;
            }
            if manager.state().can_transition_to(next) {
                manager.transition(next)?;
            }
        }
        Ok(())
    }

    fn mark_failed(&self) {
        let mut manager = self.manager();
        if manager.state().can_transition_to(ConnectionState::Failed) {
            let _ = manager.transition(ConnectionState::Failed);
        }
    }
}

impl Default for AzaleaClientAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AzaleaClientAdapter {
    fn drop(&mut self) {
        self.stop_task();
    }
}

#[async_trait::async_trait]
impl MinecraftClientAdapter for AzaleaClientAdapter {
    async fn connect(&self, config: &ClientConfig) -> Result<ConnectionInfo, ClientError> {
        {
            let mut manager = self.manager();
            match manager.state() {
                ConnectionState::Disconnected => {}
                ConnectionState::Failed => {
                    manager.transition(ConnectionState::Disconnected)?;
                }
                ConnectionState::Ready => {
                    return Err(ClientError::Internal("already connected".to_string()));
                }
                other => {
                    return Err(ClientError::Internal(format!(
                        "cannot connect while {other:?}"
                    )));
                }
            }
            manager.transition(ConnectionState::Connecting)?;
        }

        let account = match config.auth_type {
            AuthType::Offline => Account::offline(&config.username),
            AuthType::Microsoft | AuthType::Mojang => {
                self.mark_failed();
                return Err(ClientError::Unsupported(
                    "online authentication is not wired in this build".to_string(),
                ));
            }
        };

        let (status_tx, mut status_rx) =
            watch::channel(ConnectionStatus::new(ConnectionState::Connecting));

        let state = HandlerState {
            slot: Some(self.client.clone()),
            status: Some(status_tx),
        };
        let address = config.server_address.clone();
        let manager = self.manager.clone();
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();

        // Azalea's client future is `!Send`, so it gets its own thread with a
        // current-thread runtime and a `LocalSet`.
        let thread = std::thread::Builder::new()
            .name("sena-azalea".to_string())
            .spawn(move || {
                let runtime = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(runtime) => runtime,
                    Err(error) => {
                        tracing::error!(%error, "failed to build the azalea runtime");
                        let mut manager = manager.lock().unwrap_or_else(|error| error.into_inner());
                        if manager.state().can_transition_to(ConnectionState::Failed) {
                            let _ = manager.transition(ConnectionState::Failed);
                        }
                        return;
                    }
                };

                let local = tokio::task::LocalSet::new();
                local.block_on(&runtime, async move {
                    tokio::select! {
                        exit = ClientBuilder::new()
                            .set_handler(handle)
                            .set_state(state)
                            .start(account, address) => {
                            tracing::debug!(?exit, "azalea client loop ended");
                        }
                        _ = stop_rx => {
                            tracing::debug!("azalea client stop requested");
                        }
                    }

                    let mut manager = manager.lock().unwrap_or_else(|error| error.into_inner());
                    if !matches!(
                        manager.state(),
                        ConnectionState::Disconnected | ConnectionState::Failed
                    ) && manager.state().can_transition_to(ConnectionState::Failed)
                    {
                        let _ = manager.transition(ConnectionState::Failed);
                    }
                });
            })
            .map_err(|error| {
                self.mark_failed();
                ClientError::Internal(format!("failed to start the azalea thread: {error}"))
            })?;

        *self.stop.lock().unwrap_or_else(|error| error.into_inner()) = Some(stop_tx);
        *self
            .thread
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = Some(thread);

        let timeout = Duration::from_millis(config.connection_timeout_ms.max(1));
        let outcome = tokio::time::timeout(timeout, async {
            loop {
                if status_rx.changed().await.is_err() {
                    return Err(ClientError::ConnectionFailed(
                        "client task ended before becoming ready".to_string(),
                    ));
                }
                let status = status_rx.borrow().clone();
                match status.state {
                    ConnectionState::Ready => return Ok(()),
                    ConnectionState::Failed => {
                        return Err(ClientError::ConnectionFailed(
                            status.error.unwrap_or_else(|| "unknown error".to_string()),
                        ));
                    }
                    ConnectionState::Disconnected => {
                        return Err(ClientError::ConnectionFailed(
                            status
                                .error
                                .unwrap_or_else(|| "disconnected during connect".to_string()),
                        ));
                    }
                    _ => {}
                }
            }
        })
        .await;

        match outcome {
            Ok(Ok(())) => {
                self.advance_to_ready()?;
                Ok(ConnectionInfo {
                    server_address: config.server_address.clone(),
                    username: config.username.clone(),
                    connected_at: Utc::now(),
                })
            }
            Ok(Err(error)) => {
                self.mark_failed();
                self.stop_task();
                Err(error)
            }
            Err(_) => {
                self.mark_failed();
                self.stop_task();
                Err(ClientError::Timeout)
            }
        }
    }

    async fn disconnect(&self) -> Result<(), ClientError> {
        let state = self.connection_state();
        if matches!(
            state,
            ConnectionState::Disconnected | ConnectionState::Disabled
        ) {
            return Ok(());
        }

        {
            let mut manager = self.manager();
            if manager.state() == ConnectionState::Ready {
                manager.transition(ConnectionState::Disconnecting)?;
            }
        }

        let client = self
            .client
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .take();
        if let Some(client) = client {
            client.disconnect();
            client.exit();
        }
        self.stop_task();

        let mut manager = self.manager();
        if manager.state() != ConnectionState::Disconnected {
            manager.transition(ConnectionState::Disconnected)?;
        }
        Ok(())
    }

    async fn observe(&self) -> Result<WorldObservation, ClientError> {
        let client = self.client_handle()?;
        match observe_client(&client) {
            Ok(observation) => {
                self.cache.store(observation);
                Ok(self.cache.snapshot())
            }
            Err(error) => {
                self.cache.mark_stale();
                Err(error)
            }
        }
    }

    async fn execute(&self, command: ClientCommand) -> Result<ClientCommandResult, ClientError> {
        let client = self.client_handle()?;
        execute_on_client(&client, command)
    }

    fn connection_state(&self) -> ConnectionState {
        self.manager().state()
    }
}
