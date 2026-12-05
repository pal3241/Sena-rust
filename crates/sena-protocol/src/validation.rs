//! Envelope validation.

use sena_core::CoreError;

use crate::envelope::{MessageEnvelope, MessageKind, SchemaVersion};

pub fn validate_envelope(envelope: &MessageEnvelope) -> Result<(), CoreError> {
    if !envelope
        .schema_version
        .is_compatible_with(SchemaVersion::CURRENT)
    {
        return Err(CoreError::invalid(
            "schema_version",
            format!(
                "unsupported major version {} (current {})",
                envelope.schema_version.major,
                SchemaVersion::CURRENT.major
            ),
        ));
    }

    if envelope.message_id.is_nil() {
        return Err(CoreError::invalid("message_id", "must not be nil"));
    }

    if matches!(envelope.kind, MessageKind::Response | MessageKind::Error)
        && envelope.correlation_id.is_none()
    {
        return Err(CoreError::invalid(
            "correlation_id",
            "responses and errors must reference the request",
        ));
    }

    Ok(())
}
