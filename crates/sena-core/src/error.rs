//! Core error types.

use thiserror::Error;

use crate::client::ClientError;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid input for {field}: {reason}")]
    InvalidInput { field: String, reason: String },

    #[error("{entity} not found: {id}")]
    NotFound { entity: String, id: String },

    #[error("conflict: {reason}")]
    Conflict { reason: String },

    #[error("policy rejected: {reason}")]
    PolicyRejected { reason: String },

    #[error("missing capability: {capability}")]
    CapabilityMissing { capability: String },

    #[error("client error: {0}")]
    Client(#[from] ClientError),

    #[error("storage error: {0}")]
    Storage(String),

    #[error("unsupported operation: {0}")]
    Unsupported(String),

    #[error("serialization error: {0}")]
    Serialization(String),

    #[error("not implemented: {feature}")]
    NotImplemented { feature: String },

    #[error("internal error: {0}")]
    Internal(String),
}

impl CoreError {
    pub fn invalid(field: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::InvalidInput {
            field: field.into(),
            reason: reason.into(),
        }
    }

    pub fn conflict(reason: impl Into<String>) -> Self {
        Self::Conflict {
            reason: reason.into(),
        }
    }

    pub fn policy(reason: impl Into<String>) -> Self {
        Self::PolicyRejected {
            reason: reason.into(),
        }
    }
}
