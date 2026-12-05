//! Contract tests for the Azalea connection lifecycle.

use std::time::Duration;

use sena_client::{AzaleaClientAdapter, ConnectionManager};
use sena_core::{ClientError, ConnectionState, MinecraftClientAdapter};

#[test]
fn manager_starts_disconnected() {
    let manager = ConnectionManager::new();
    assert_eq!(manager.state(), ConnectionState::Disconnected);
}

#[test]
fn the_documented_path_reaches_ready() {
    let mut manager = ConnectionManager::new();
    for next in [
        ConnectionState::Connecting,
        ConnectionState::Authenticating,
        ConnectionState::JoiningWorld,
        ConnectionState::Synchronizing,
        ConnectionState::Ready,
    ] {
        manager.transition(next).unwrap();
    }
    assert_eq!(manager.state(), ConnectionState::Ready);

    manager.transition(ConnectionState::Disconnecting).unwrap();
    manager.transition(ConnectionState::Disconnected).unwrap();
    assert_eq!(manager.state(), ConnectionState::Disconnected);
}

#[test]
fn illegal_transitions_are_rejected() {
    let mut manager = ConnectionManager::new();
    assert!(manager.transition(ConnectionState::Ready).is_err());
    assert_eq!(manager.state(), ConnectionState::Disconnected);

    manager.transition(ConnectionState::Connecting).unwrap();
    assert!(manager.transition(ConnectionState::Synchronizing).is_err());
}

#[test]
fn failure_can_enter_retry_then_failed() {
    let mut manager = ConnectionManager::new();
    manager.transition(ConnectionState::Connecting).unwrap();
    manager.transition(ConnectionState::RetryWait).unwrap();
    manager.transition(ConnectionState::Connecting).unwrap();
    manager.transition(ConnectionState::Failed).unwrap();
    assert!(manager.state().is_terminal());
    assert!(manager.transition(ConnectionState::Ready).is_err());
}

#[test]
fn backoff_grows_and_is_capped() {
    let first = ConnectionManager::next_retry_delay(0);
    let second = ConnectionManager::next_retry_delay(1);
    let later = ConnectionManager::next_retry_delay(4);
    let capped = ConnectionManager::next_retry_delay(50);

    assert!(first >= Duration::from_millis(250));
    assert!(second > first);
    assert!(later > second);
    assert!(capped <= Duration::from_secs(30));
}

#[tokio::test]
async fn a_new_adapter_is_disconnected_and_refuses_observations() {
    let adapter = AzaleaClientAdapter::new();
    assert_eq!(adapter.connection_state(), ConnectionState::Disconnected);
    assert!(matches!(
        adapter.observe().await,
        Err(ClientError::NotConnected)
    ));
}
