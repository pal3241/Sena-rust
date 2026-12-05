//! Message envelopes shared by events, commands, responses, and errors.

use chrono::{DateTime, Utc};
use sena_core::CoreError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SchemaVersion {
    pub major: u16,
    pub minor: u16,
}

impl SchemaVersion {
    pub const CURRENT: Self = Self { major: 1, minor: 0 };

    pub fn is_compatible_with(self, other: Self) -> bool {
        self.major == other.major
    }
}

impl Default for SchemaVersion {
    fn default() -> Self {
        Self::CURRENT
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageKind {
    Event,
    Command,
    Response,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageEnvelope {
    pub message_id: Uuid,
    pub correlation_id: Option<Uuid>,
    pub schema_version: SchemaVersion,
    pub kind: MessageKind,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

impl MessageEnvelope {
    pub fn new(kind: MessageKind, payload: serde_json::Value) -> Self {
        Self {
            message_id: Uuid::now_v7(),
            correlation_id: None,
            schema_version: SchemaVersion::CURRENT,
            kind,
            payload,
            created_at: Utc::now(),
        }
    }

    pub fn event<T: Serialize>(payload: &T) -> Result<Self, CoreError> {
        Ok(Self::new(MessageKind::Event, to_value(payload)?))
    }

    pub fn command<T: Serialize>(payload: &T) -> Result<Self, CoreError> {
        Ok(Self::new(MessageKind::Command, to_value(payload)?))
    }

    pub fn with_correlation(mut self, correlation_id: Uuid) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }
}

fn to_value<T: Serialize>(payload: &T) -> Result<serde_json::Value, CoreError> {
    serde_json::to_value(payload).map_err(|error| CoreError::Serialization(error.to_string()))
}
