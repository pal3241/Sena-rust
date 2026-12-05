//! Contract tests for protocol envelopes, serialization, and validation.

use sena_protocol::{
    decode_envelope, encode_envelope, validate_envelope, MessageEnvelope, MessageKind,
    SchemaVersion,
};

#[test]
fn envelope_roundtrips_through_json() {
    let envelope = MessageEnvelope::event(&serde_json::json!({ "kind": "test" })).unwrap();
    let bytes = encode_envelope(&envelope).unwrap();
    let decoded = decode_envelope(&bytes).unwrap();
    assert_eq!(envelope.message_id, decoded.message_id);
    assert_eq!(decoded.kind, MessageKind::Event);
}

#[test]
fn future_major_versions_are_rejected() {
    let mut envelope = MessageEnvelope::new(MessageKind::Event, serde_json::json!({}));
    envelope.schema_version.major = 99;
    assert!(validate_envelope(&envelope).is_err());
}

#[test]
fn responses_require_a_correlation_id() {
    let envelope = MessageEnvelope::new(MessageKind::Response, serde_json::json!({}));
    assert!(validate_envelope(&envelope).is_err());

    let correlated = envelope.with_correlation(uuid::Uuid::now_v7());
    assert!(validate_envelope(&correlated).is_ok());
}

#[test]
fn events_do_not_require_a_correlation_id() {
    let envelope = MessageEnvelope::new(MessageKind::Event, serde_json::json!({}));
    assert!(validate_envelope(&envelope).is_ok());
}

#[test]
fn nil_message_ids_are_rejected() {
    let mut envelope = MessageEnvelope::new(MessageKind::Event, serde_json::json!({}));
    envelope.message_id = uuid::Uuid::nil();
    assert!(validate_envelope(&envelope).is_err());
}

#[test]
fn decoding_validates_the_envelope() {
    let mut envelope = MessageEnvelope::new(MessageKind::Response, serde_json::json!({}));
    let bytes = serde_json::to_vec(&envelope).unwrap();
    assert!(decode_envelope(&bytes).is_err());

    envelope.correlation_id = Some(uuid::Uuid::now_v7());
    let bytes = serde_json::to_vec(&envelope).unwrap();
    assert!(decode_envelope(&bytes).is_ok());
}

#[test]
fn schema_versions_are_compatible_only_within_a_major_version() {
    assert!(SchemaVersion::CURRENT.is_compatible_with(SchemaVersion::CURRENT));
    assert!(!SchemaVersion::CURRENT.is_compatible_with(SchemaVersion { major: 2, minor: 0 }));
}
