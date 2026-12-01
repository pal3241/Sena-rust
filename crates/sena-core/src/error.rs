//! Core error types for the Sena system.

use std::fmt;
use thiserror::Error;
use crate::identity::*;

/// Core error type for the Sena system.
#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Agent not found: {0}")]
    AgentNotFound(AgentId),

    #[error("Agent already exists: {0}")]
    AgentAlreadyExists(AgentId),

    #[error("Group not found: {0}")]
    GroupNotFound(GroupId),

    #[error("Group already exists: {0}")]
    GroupAlreadyExists(GroupId),

    #[error("Task not found: {0}")]
    TaskNotFound(TaskId),

    #[error("Task already exists: {0}")]
    TaskAlreadyExists(TaskId),

    #[error("Swarm not found: {0}")]
    SwarmNotFound(SwarmId),

    #[error("Invalid agent state transition: {from:?} -> {to:?}")]
    InvalidStateTransition { from: AgentStatus, to: AgentStatus },

    #[error("Invalid group state transition: {from:?} -> {to:?}")]
    InvalidGroupStateTransition { from: GroupStatus, to: GroupStatus },

    #[error("Invalid task state transition: {from:?} -> {to:?}")]
    InvalidTaskStateTransition { from: TaskStatus, to: TaskStatus },

    #[error("Capability not found: {0}")]
    CapabilityNotFound(String),

    #[error("Insufficient capability: {capability} (required: {required}, have: {actual})")]
    InsufficientCapability {
        capability: String,
        required: u8,
        actual: u8,
    },

    #[error("Capability conflict: {0}")]
    CapabilityConflict(String),

    #[error("Resource not available: {item} (requested: {requested}, available: {available})")]
    ResourceNotAvailable {
        item: String,
        requested: u32,
        available: u32,
    },

    #[error("Resource reservation failed: {0}")]
    ResourceReservationFailed(String),

    #[error("Handoff failed: {reason}")]
    HandoffFailed { reason: String },

    #[error("Handoff rejected: {reason}")]
    HandoffRejected { reason: String },

    #[error("Handoff expired: {handoff_id}")]
    HandoffExpired(HandoffId),

    #[error("Help request not found: {0}")]
    HelpRequestNotFound(HelpRequestId),

    #[error("Help request expired: {0}")]
    HelpRequestExpired(HelpRequestId),

    #[error("Help request rejected: {reason}")]
    HelpRequestRejected { reason: String },

    #[error("Communication failed: {0}")]
    CommunicationFailed(String),

    #[error("Message delivery failed: {message_id} to {target:?}")]
    MessageDeliveryFailed { message_id: MessageId, target: MessageTarget },

    #[error("Knowledge not found: {0}")]
    KnowledgeNotFound(KnowledgeId),

    #[error("Knowledge validation failed: {reason}")]
    KnowledgeValidationFailed { reason: String },

    #[error("Knowledge revoked: {knowledge_id}")]
    KnowledgeRevoked(KnowledgeId),

    #[error("Knowledge quarantined: {knowledge_id}")]
    KnowledgeQuarantined(KnowledgeId),

    #[error("Strategy not found: {0}")]
    StrategyNotFound(StrategyId),

    #[error("Strategy validation failed: {reason}")]
    StrategyValidationFailed { reason: String },

    #[error("Strategy rollback failed: {reason}")]
    StrategyRollbackFailed { reason: String },

    #[error("Experience not found: {0}")]
    ExperienceNotFound(ExperienceId),

    #[error("Experience capture failed: {reason}")]
    ExperienceCaptureFailed { reason: String },

    #[error("Memory storage error: {0}")]
    MemoryStorageError(String),

    #[error("Memory synchronization failed: {reason}")]
    MemorySyncFailed { reason: String },

    #[error("Decision engine error: {0}")]
    DecisionEngineError(String),

    #[error("No valid candidate actions")]
    NoValidActions,

    #[error("Safety gate rejected action: {reason}")]
    SafetyGateRejected { reason: String },

    #[error("Policy violation: {policy} - {reason}")]
    PolicyViolation { policy: String, reason: String },

    #[error("LLM provider error: {provider} - {error}")]
    LlmProviderError { provider: String, error: String },

    #[error("LLM provider unavailable: {provider}")]
    LlmProviderUnavailable { provider: String },

    #[error("LLM response validation failed: {reason}")]
    LlmResponseInvalid { reason: String },

    #[error("LLM timeout: {provider}")]
    LlmTimeout { provider: String },

    #[error("VLM error: {0}")]
    VlmError(String),

    #[error("Navigation failed: {reason}")]
    NavigationFailed { reason: String },

    #[error("Path not found: {from} to {to}")]
    PathNotFound { from: WorldPosition, to: WorldPosition },

    #[error("Action execution failed: {action} - {reason}")]
    ActionExecutionFailed { action: String, reason: String },

    #[error("Action timeout: {action}")]
    ActionTimeout { action: String },

    #[error("Action cancelled: {action}")]
    ActionCancelled { action: String },

    #[error("Minecraft connection error: {0}")]
    MinecraftConnectionError(String),

    #[error("Minecraft protocol error: {0}")]
    MinecraftProtocolError(String),

    #[error("Configuration error: {0}")]
    ConfigurationError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Deserialization error: {0}")]
    DeserializationError(String),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Migration error: {0}")]
    MigrationError(String),

    #[error("Concurrency error: {0}")]
    ConcurrencyError(String),

    #[error("Timeout: {operation}")]
    Timeout { operation: String },

    #[error("Not implemented: {feature}")]
    NotImplemented { feature: String },

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Invalid input: {field} - {reason}")]
    InvalidInput { field: String, reason: String },

    #[error("Permission denied: {action} for {subject}")]
    PermissionDenied { action: String, subject: String },

    #[error("Version conflict: expected {expected}, got {actual}")]
    VersionConflict { expected: u64, actual: u64 },

    #[error("Dependency not satisfied: {dependency}")]
    DependencyNotSatisfied { dependency: String },

    #[error("Circuit breaker open: {service}")]
    CircuitBreakerOpen { service: String },

    #[error("Rate limited: {service}")]
    RateLimited { service: String },

    #[error("Token budget exceeded: {provider}")]
    TokenBudgetExceeded { provider: String },
}

impl CoreError {
    /// Returns true if this error is recoverable.
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            CoreError::ResourceNotAvailable { .. }
                | CoreError::HandoffRejected { .. }
                | CoreError::HelpRequestRejected { .. }
                | CoreError::CommunicationFailed(_)
                | CoreError::MessageDeliveryFailed { .. }
                | CoreError::KnowledgeValidationFailed { .. }
                | CoreError::StrategyValidationFailed { .. }
                | CoreError::NavigationFailed { .. }
                | CoreError::PathNotFound { .. }
                | CoreError::ActionExecutionFailed { .. }
                | CoreError::ActionTimeout { .. }
                | CoreError::LlmProviderError { .. }
                | CoreError::LlmProviderUnavailable { .. }
                | CoreError::LlmTimeout { .. }
                | CoreError::VlmError(_)
                | CoreError::Timeout { .. }
                | CoreError::RateLimited { .. }
                | CoreError::CircuitBreakerOpen { .. }
        )
    }

    /// Returns true if this error should trigger a handoff.
    pub fn should_handoff(&self) -> bool {
        matches!(
            self,
            CoreError::AgentNotFound(_)
                | CoreError::InvalidStateTransition { .. }
                | CoreError::InsufficientCapability { .. }
                | CoreError::ActionExecutionFailed { .. }
                | CoreError::NavigationFailed { .. }
                | CoreError::MinecraftConnectionError(_)
                | CoreError::MinecraftProtocolError(_)
        )
    }

    /// Returns the error category for metrics.
    pub fn category(&self) -> &'static str {
        match self {
            CoreError::AgentNotFound(_) | CoreError::AgentAlreadyExists(_)
                | CoreError::InvalidStateTransition { .. } => "agent",
            CoreError::GroupNotFound(_) | CoreError::GroupAlreadyExists(_)
                | CoreError::InvalidGroupStateTransition { .. } => "group",
            CoreError::TaskNotFound(_) | CoreError::TaskAlreadyExists(_)
                | CoreError::InvalidTaskStateTransition { .. } => "task",
            CoreError::SwarmNotFound(_) => "swarm",
            CoreError::CapabilityNotFound(_)
                | CoreError::InsufficientCapability { .. }
                | CoreError::CapabilityConflict(_) => "capability",
            CoreError::ResourceNotAvailable { .. }
                | CoreError::ResourceReservationFailed(_) => "resource",
            CoreError::HandoffFailed { .. }
                | CoreError::HandoffRejected { .. }
                | CoreError::HandoffExpired(_) => "handoff",
            CoreError::HelpRequestNotFound(_)
                | CoreError::HelpRequestExpired(_)
                | CoreError::HelpRequestRejected { .. } => "help",
            CoreError::CommunicationFailed(_)
                | CoreError::MessageDeliveryFailed { .. } => "communication",
            CoreError::KnowledgeNotFound(_)
                | CoreError::KnowledgeValidationFailed { .. }
                | CoreError::KnowledgeRevoked(_)
                | CoreError::KnowledgeQuarantined(_) => "knowledge",
            CoreError::StrategyNotFound(_)
                | CoreError::StrategyValidationFailed { .. }
                | CoreError::StrategyRollbackFailed { .. } => "strategy",
            CoreError::ExperienceNotFound(_)
                | CoreError::ExperienceCaptureFailed { .. } => "experience",
            CoreError::MemoryStorageError(_)
                | CoreError::MemorySyncFailed { .. } => "memory",
            CoreError::DecisionEngineError(_)
                | CoreError::NoValidActions
                | CoreError::SafetyGateRejected { .. } => "decision",
            CoreError::PolicyViolation { .. } => "policy",
            CoreError::LlmProviderError { .. }
                | CoreError::LlmProviderUnavailable { .. }
                | CoreError::LlmResponseInvalid { .. }
                | CoreError::LlmTimeout { .. }
                | CoreError::TokenBudgetExceeded { .. } => "llm",
            CoreError::VlmError(_) => "vlm",
            CoreError::NavigationFailed { .. }
                | CoreError::PathNotFound { .. } => "navigation",
            CoreError::ActionExecutionFailed { .. }
                | CoreError::ActionTimeout { .. }
                | CoreError::ActionCancelled { .. } => "action",
            CoreError::MinecraftConnectionError(_)
                | CoreError::MinecraftProtocolError(_) => "minecraft",
            CoreError::ConfigurationError(_) => "config",
            CoreError::SerializationError(_)
                | CoreError::DeserializationError(_) => "serialization",
            CoreError::DatabaseError(_)
                | CoreError::MigrationError(_) => "database",
            CoreError::ConcurrencyError(_) => "concurrency",
            CoreError::Timeout { .. } => "timeout",
            CoreError::NotImplemented { .. } => "not_implemented",
            CoreError::Internal(_) => "internal",
            CoreError::InvalidInput { .. } => "invalid_input",
            CoreError::PermissionDenied { .. } => "permission",
            CoreError::VersionConflict { .. } => "version_conflict",
            CoreError::DependencyNotSatisfied { .. } => "dependency",
            CoreError::CircuitBreakerOpen { .. } => "circuit_breaker",
            CoreError::RateLimited { .. } => "rate_limit",
        }
    }
}

/// Result type alias for Sena core operations.
pub type CoreResult<T> = Result<T, CoreError>;

/// Trait for converting errors to CoreError.
pub trait IntoCoreError {
    fn into_core_error(self) -> CoreError;
}

impl<E: std::error::Error + Send + Sync + 'static> IntoCoreError for E {
    fn into_core_error(self) -> CoreError {
        CoreError::Internal(self.to_string())
    }
}

/// Helper macro for creating internal errors.
#[macro_export]
macro_rules! internal_error {
    ($($arg:tt)*) => {
        CoreError::Internal(format!($($arg)*))
    };
}

/// Helper macro for creating invalid input errors.
#[macro_export]
macro_rules! invalid_input {
    ($field:expr, $($arg:tt)*) => {
        CoreError::InvalidInput {
            field: $field.to_string(),
            reason: format!($($arg)*),
        }
    };
}

/// Helper macro for creating not implemented errors.
#[macro_export]
macro_rules! not_implemented {
    ($feature:expr) => {
        CoreError::NotImplemented {
            feature: $feature.to_string(),
        }
    };
}