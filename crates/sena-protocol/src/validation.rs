//! Validation for Sena protocol messages.

use std::collections::HashSet;
use crate::envelope::*;
use sena_core::identity::*;
use sena_core::event::EventBase;
use sena_core::command::CommandBase;
use chrono::{DateTime, Utc, Duration};

/// Validation result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationResult {
    Valid,
    Invalid(Vec<ValidationError>),
    Warning(Vec<ValidationWarning>),
}

impl ValidationResult {
    pub fn is_valid(&self) -> bool {
        matches!(self, ValidationResult::Valid)
    }

    pub fn has_errors(&self) -> bool {
        matches!(self, ValidationResult::Invalid(_))
    }

    pub fn has_warnings(&self) -> bool {
        matches!(self, ValidationResult::Warning(_))
    }

    pub fn merge(self, other: ValidationResult) -> ValidationResult {
        match (self, other) {
            (ValidationResult::Valid, ValidationResult::Valid) => ValidationResult::Valid,
            (ValidationResult::Invalid(mut e1), ValidationResult::Invalid(e2)) => {
                e1.extend(e2);
                ValidationResult::Invalid(e1)
            }
            (ValidationResult::Invalid(e), ValidationResult::Valid) => ValidationResult::Invalid(e),
            (ValidationResult::Valid, ValidationResult::Invalid(e)) => ValidationResult::Invalid(e),
            (ValidationResult::Warning(mut w1), ValidationResult::Warning(w2)) => {
                w1.extend(w2);
                ValidationResult::Warning(w1)
            }
            (ValidationResult::Warning(w), ValidationResult::Valid) => ValidationResult::Warning(w),
            (ValidationResult::Valid, ValidationResult::Warning(w)) => ValidationResult::Warning(w),
            (ValidationResult::Invalid(e), ValidationResult::Warning(w)) => ValidationResult::Invalid(e),
            (ValidationResult::Warning(w), ValidationResult::Invalid(e)) => ValidationResult::Invalid(e),
        }
    }
}

/// Validation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub field: String,
    pub code: ValidationErrorCode,
    pub message: String,
}

/// Validation error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ValidationErrorCode {
    MissingField,
    InvalidFormat,
    InvalidValue,
    OutOfRange,
    VersionMismatch,
    Expired,
    TooLarge,
    UnknownType,
    MissingRequired,
    DuplicateId,
    CircularReference,
    SchemaViolation,
}

/// Validation warning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationWarning {
    pub field: String,
    pub code: ValidationWarningCode,
    pub message: String,
}

/// Validation warning codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ValidationWarningCode {
    DeprecatedField,
    NearExpiration,
    LargePayload,
    LowPriority,
    UnusedField,
    PerformanceConcern,
}

/// Validator for protocol messages.
pub struct ProtocolValidator {
    max_message_size: usize,
    max_ttl_ms: u64,
    allowed_protocol_versions: HashSet<u32>,
    strict_mode: bool,
}

impl ProtocolValidator {
    pub fn new() -> Self {
        let mut versions = HashSet::new();
        versions.insert(PROTOCOL_VERSION);
        Self {
            max_message_size: 1024 * 1024, // 1 MB
            max_ttl_ms: 300_000, // 5 minutes
            allowed_protocol_versions: versions,
            strict_mode: false,
        }
    }

    pub fn with_max_size(mut self, size: usize) -> Self {
        self.max_message_size = size;
        self
    }

    pub fn with_max_ttl(mut self, ttl_ms: u64) -> Self {
        self.max_ttl_ms = ttl_ms;
        self
    }

    pub fn with_allowed_versions(mut self, versions: Vec<u32>) -> Self {
        self.allowed_protocol_versions = versions.into_iter().collect();
        self
    }

    pub fn with_strict_mode(mut self, strict: bool) -> Self {
        self.strict_mode = strict;
        self
    }

    /// Validate an envelope header.
    pub fn validate_header(&self, header: &EnvelopeHeader) -> ValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Check protocol version
        if !self.allowed_protocol_versions.contains(&header.protocol_version) {
            errors.push(ValidationError {
                field: "protocol_version".to_string(),
                code: ValidationErrorCode::VersionMismatch,
                message: format!("Unsupported protocol version: {}", header.protocol_version),
            });
        }

        // Check timestamp not in future (with small tolerance)
        let now = Utc::now();
        if header.timestamp > now + Duration::seconds(10) {
            errors.push(ValidationError {
                field: "timestamp".to_string(),
                code: ValidationErrorCode::InvalidValue,
                message: "Timestamp is in the future".to_string(),
            });
        }

        // Check TTL
        if let Some(ttl) = header.ttl_ms {
            if ttl > self.max_ttl_ms {
                warnings.push(ValidationWarning {
                    field: "ttl_ms".to_string(),
                    code: ValidationWarningCode::PerformanceConcern,
                    message: format!("TTL {}ms exceeds recommended maximum of {}ms", ttl, self.max_ttl_ms),
                });
            }
            if ttl == 0 {
                errors.push(ValidationError {
                    field: "ttl_ms".to_string(),
                    code: ValidationErrorCode::InvalidValue,
                    message: "TTL cannot be zero".to_string(),
                });
            }
        } else if self.strict_mode {
            warnings.push(ValidationWarning {
                field: "ttl_ms".to_string(),
                code: ValidationWarningCode::PerformanceConcern,
                message: "No TTL set - message may live indefinitely".to_string(),
            });
        }

        // Check message expiration
        if header.is_expired() {
            errors.push(ValidationError {
                field: "timestamp".to_string(),
                code: ValidationErrorCode::Expired,
                message: "Message has expired".to_string(),
            });
        }

        // Check priority
        if header.priority == MessagePriority::Critical && !self.is_system_source(&header.source) {
            warnings.push(ValidationWarning {
                field: "priority".to_string(),
                code: ValidationWarningCode::PerformanceConcern,
                message: "Critical priority used by non-system source".to_string(),
            });
        }

        if errors.is_empty() && warnings.is_empty() {
            ValidationResult::Valid
        } else if errors.is_empty() {
            ValidationResult::Warning(warnings)
        } else {
            ValidationResult::Invalid(errors)
        }
    }

    /// Validate an event envelope.
    pub fn validate_event<T>(&self, envelope: &Envelope<T>) -> ValidationResult
    where
        T: std::fmt::Debug,
    {
        let mut result = self.validate_header(&envelope.header);

        // Check message type matches
        if envelope.header.message_type != MessageType::Event {
            result = result.merge(ValidationResult::Invalid(vec![ValidationError {
                field: "message_type".to_string(),
                code: ValidationErrorCode::InvalidValue,
                message: "Event envelope must have Event message type".to_string(),
            }]));
        }

        result
    }

    /// Validate a command envelope.
    pub fn validate_command<T>(&self, envelope: &Envelope<T>) -> ValidationResult
    where
        T: std::fmt::Debug,
    {
        let mut result = self.validate_header(&envelope.header);

        if envelope.header.message_type != MessageType::Command {
            result = result.merge(ValidationResult::Invalid(vec![ValidationError {
                field: "message_type".to_string(),
                code: ValidationErrorCode::InvalidValue,
                message: "Command envelope must have Command message type".to_string(),
            }]));
        }

        // Check timeout for commands
        if envelope.header.ttl_ms.is_none() {
            result = result.merge(ValidationResult::Warning(vec![ValidationWarning {
                field: "ttl_ms".to_string(),
                code: ValidationWarningCode::PerformanceConcern,
                message: "Commands should have a timeout".to_string(),
            }]));
        }

        result
    }

    /// Validate message size.
    pub fn validate_size(&self, size: usize) -> ValidationResult {
        if size > self.max_message_size {
            ValidationResult::Invalid(vec![ValidationError {
                field: "payload_size".to_string(),
                code: ValidationErrorCode::TooLarge,
                message: format!("Message size {} bytes exceeds maximum {} bytes", size, self.max_message_size),
            }])
        } else if size > self.max_message_size / 2 {
            ValidationResult::Warning(vec![ValidationWarning {
                field: "payload_size".to_string(),
                code: ValidationWarningCode::LargePayload,
                message: format!("Message size {} bytes is large", size),
            }])
        } else {
            ValidationResult::Valid
        }
    }

    /// Validate event base.
    pub fn validate_event_base(&self, base: &EventBase) -> ValidationResult {
        let mut errors = Vec::new();

        if base.event_type.is_empty() {
            errors.push(ValidationError {
                field: "event_type".to_string(),
                code: ValidationErrorCode::MissingRequired,
                message: "Event type cannot be empty".to_string(),
            });
        }

        if base.schema_version == 0 {
            errors.push(ValidationError {
                field: "schema_version".to_string(),
                code: ValidationErrorCode::InvalidValue,
                message: "Schema version must be > 0".to_string(),
            });
        }

        if base.timestamp > Utc::now() + Duration::seconds(10) {
            errors.push(ValidationError {
                field: "timestamp".to_string(),
                code: ValidationErrorCode::InvalidValue,
                message: "Event timestamp is in the future".to_string(),
            });
        }

        if errors.is_empty() {
            ValidationResult::Valid
        } else {
            ValidationResult::Invalid(errors)
        }
    }

    /// Validate command base.
    pub fn validate_command_base(&self, base: &CommandBase) -> ValidationResult {
        let mut errors = Vec::new();

        if base.command_type.is_empty() {
            errors.push(ValidationError {
                field: "command_type".to_string(),
                code: ValidationErrorCode::MissingRequired,
                message: "Command type cannot be empty".to_string(),
            });
        }

        if base.schema_version == 0 {
            errors.push(ValidationError {
                field: "schema_version".to_string(),
                code: ValidationErrorCode::InvalidValue,
                message: "Schema version must be > 0".to_string(),
            });
        }

        if base.timestamp > Utc::now() + Duration::seconds(10) {
            errors.push(ValidationError {
                field: "timestamp".to_string(),
                code: ValidationErrorCode::InvalidValue,
                message: "Command timestamp is in the future".to_string(),
            });
        }

        if let Some(timeout) = base.timeout_ms {
            if timeout == 0 {
                errors.push(ValidationError {
                    field: "timeout_ms".to_string(),
                    code: ValidationErrorCode::InvalidValue,
                    message: "Timeout cannot be zero".to_string(),
                });
            }
        }

        if errors.is_empty() {
            ValidationResult::Valid
        } else {
            ValidationResult::Invalid(errors)
        }
    }

    fn is_system_source(&self, source: &MessageSource) -> bool {
        matches!(source, MessageSource::Hive | MessageSource::System(_))
    }
}

impl Default for ProtocolValidator {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for self-validating types.
pub trait Validate {
    fn validate(&self, validator: &ProtocolValidator) -> ValidationResult;
}

impl Validate for EnvelopeHeader {
    fn validate(&self, validator: &ProtocolValidator) -> ValidationResult {
        validator.validate_header(self)
    }
}

impl Validate for EventBase {
    fn validate(&self, validator: &ProtocolValidator) -> ValidationResult {
        validator.validate_event_base(self)
    }
}

impl Validate for CommandBase {
    fn validate(&self, validator: &ProtocolValidator) -> ValidationResult {
        validator.validate_command_base(self)
    }
}