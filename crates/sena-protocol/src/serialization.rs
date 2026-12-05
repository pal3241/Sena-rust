//! Serialization helpers.

use sena_core::CoreError;
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::envelope::MessageEnvelope;

pub fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, CoreError> {
    serde_json::to_vec(value).map_err(|error| CoreError::Serialization(error.to_string()))
}

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, CoreError> {
    serde_json::from_slice(bytes).map_err(|error| CoreError::Serialization(error.to_string()))
}

pub fn encode_envelope(envelope: &MessageEnvelope) -> Result<Vec<u8>, CoreError> {
    encode(envelope)
}

pub fn decode_envelope(bytes: &[u8]) -> Result<MessageEnvelope, CoreError> {
    let envelope: MessageEnvelope = decode(bytes)?;
    crate::validation::validate_envelope(&envelope)?;
    Ok(envelope)
}
