//! Contract tests for observation caching and the mock client adapter.

use sena_client::{MockClientAdapter, ObservationCache};
use sena_core::{
    ClientCommand, ClientConfig, ConnectionState, MinecraftClientAdapter, WorldObservation,
};

#[test]
fn observation_cache_starts_stale_with_zero_sequence() {
    let cache = ObservationCache::new();
    let snapshot = cache.snapshot();
    assert!(snapshot.stale);
    assert_eq!(cache.sequence(), 0);
}

#[test]
fn storing_an_observation_advances_the_sequence_and_clears_stale() {
    let cache = ObservationCache::new();
    let sequence = cache.store(WorldObservation::empty());
    assert_eq!(sequence, 1);
    assert_eq!(cache.sequence(), 1);

    let snapshot = cache.snapshot();
    assert!(!snapshot.stale);
    assert_eq!(snapshot.sequence, 1);
    assert!(snapshot.observed_at.is_some());
}

#[test]
fn mark_stale_preserves_the_last_snapshot() {
    let cache = ObservationCache::new();
    cache.store(WorldObservation::empty());
    cache.mark_stale();

    let snapshot = cache.snapshot();
    assert!(snapshot.stale);
    assert_eq!(snapshot.sequence, 1);
}

#[tokio::test]
async fn mock_adapter_refuses_commands_while_disconnected() {
    let adapter = MockClientAdapter::new();
    assert_eq!(adapter.connection_state(), ConnectionState::Disconnected);
    assert!(adapter.observe().await.is_err());
    assert!(adapter
        .execute(ClientCommand::Chat {
            message: "hello".to_string(),
        })
        .await
        .is_err());
    assert!(adapter.recorded_commands().is_empty());
}

#[tokio::test]
async fn mock_adapter_records_commands_when_ready() {
    let adapter = MockClientAdapter::new();
    adapter.connect(&ClientConfig::default()).await.unwrap();
    assert!(adapter.connection_state().is_ready());

    adapter
        .execute(ClientCommand::Chat {
            message: "hello".to_string(),
        })
        .await
        .unwrap();
    adapter.execute(ClientCommand::Stop).await.unwrap();

    let commands = adapter.recorded_commands();
    assert_eq!(commands.len(), 2);
    assert_eq!(
        commands[0],
        ClientCommand::Chat {
            message: "hello".to_string()
        }
    );
    assert_eq!(commands[1], ClientCommand::Stop);
}

#[tokio::test]
async fn mock_adapter_observations_advance_after_connect() {
    let adapter = MockClientAdapter::new();
    adapter.connect(&ClientConfig::default()).await.unwrap();

    let first = adapter.observe().await.unwrap();
    let second = adapter.observe().await.unwrap();
    assert!(second.sequence > first.sequence);

    adapter.disconnect().await.unwrap();
    assert_eq!(adapter.connection_state(), ConnectionState::Disconnected);
    assert!(adapter.observe().await.is_err());
}
