//! Message envelope for Sena protocol.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::serialization::{Serializable, SerializationFormat};
use sena_core::identity::*;
use sena_core::event::EventBase;
use sena_core::command::CommandBase;
use chrono::{DateTime, Utc};

/// Current protocol version.
pub const PROTOCOL_VERSION: u32 = 1;

/// Message envelope that wraps all protocol messages.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope<T> {
    pub header: EnvelopeHeader,
    pub payload: T,
}

/// Envelope header with routing and metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvelopeHeader {
    pub message_id: Uuid,
    pub protocol_version: u32,
    pub timestamp: DateTime<Utc>,
    pub source: MessageSource,
    pub destination: MessageDestination,
    pub message_type: MessageType,
    pub correlation_id: Option<CorrelationId>,
    pub reply_to: Option<MessageDestination>,
    pub priority: MessagePriority,
    pub ttl_ms: Option<u64>,
    pub headers: HashMap<String, String>,
    pub compression: Option<CompressionAlgorithm>,
    pub encryption: Option<EncryptionAlgorithm>,
}

/// Message source.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MessageSource {
    Agent(AgentId),
    Group(GroupId),
    Swarm(SwarmId),
    Hive,
    System(String),
    External(String),
}

/// Message destination.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MessageDestination {
    Agent(AgentId),
    Group(GroupId),
    Swarm(SwarmId),
    Hive,
    Broadcast,
    Reply(Uuid), // Reply to specific message
}

/// Message type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MessageType {
    // Events
    Event,
    // Commands
    Command,
    CommandResponse,
    // Queries
    Query,
    QueryResponse,
    // Streaming
    StreamStart,
    StreamData,
    StreamEnd,
    // Control
    Heartbeat,
    Ack,
    Nak,
    // Protocol
    Handshake,
    HandshakeAck,
    ProtocolError,
}

/// Message priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MessagePriority {
    Low = 1,
    Normal = 2,
    High = 3,
    Critical = 4,
}

impl Default for MessagePriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// Compression algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompressionAlgorithm {
    None,
    Lz4,
    Zstd,
    Gzip,
}

/// Encryption algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EncryptionAlgorithm {
    None,
    Aes256Gcm,
    ChaCha20Poly1305,
}

impl EnvelopeHeader {
    pub fn new(
        source: MessageSource,
        destination: MessageDestination,
        message_type: MessageType,
    ) -> Self {
        Self {
            message_id: Uuid::new_v4(),
            protocol_version: PROTOCOL_VERSION,
            timestamp: Utc::now(),
            source,
            destination,
            message_type,
            correlation_id: None,
            reply_to: None,
            priority: MessagePriority::Normal,
            ttl_ms: None,
            headers: HashMap::new(),
            compression: None,
            encryption: None,
        }
    }

    pub fn with_correlation(mut self, correlation_id: CorrelationId) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }

    pub fn with_reply_to(mut self, destination: MessageDestination) -> Self {
        self.reply_to = Some(destination);
        self
    }

    pub fn with_priority(mut self, priority: MessagePriority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_ttl(mut self, ttl_ms: u64) -> Self {
        self.ttl_ms = Some(ttl_ms);
        self
    }

    pub fn with_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(key.into(), value.into());
        self
    }

    pub fn with_compression(mut self, algorithm: CompressionAlgorithm) -> Self {
        self.compression = Some(algorithm);
        self
    }

    pub fn with_encryption(mut self, algorithm: EncryptionAlgorithm) -> Self {
        self.encryption = Some(algorithm);
        self
    }

    /// Check if the message has expired.
    pub fn is_expired(&self) -> bool {
        if let Some(ttl_ms) = self.ttl_ms {
            let elapsed = Utc::now().signed_duration_since(self.timestamp);
            elapsed.num_milliseconds() as u64 > ttl_ms
        } else {
            false
        }
    }

    /// Create a reply envelope header.
    pub fn create_reply(&self, source: MessageSource) -> Self {
        Self {
            message_id: Uuid::new_v4(),
            protocol_version: self.protocol_version,
            timestamp: Utc::now(),
            source,
            destination: self.source.clone().into(),
            message_type: match self.message_type {
                MessageType::Command => MessageType::CommandResponse,
                MessageType::Query => MessageType::QueryResponse,
                _ => MessageType::Ack,
            },
            correlation_id: self.correlation_id,
            reply_to: None,
            priority: self.priority,
            ttl_ms: None,
            headers: HashMap::new(),
            compression: self.compression,
            encryption: self.encryption,
        }
    }
}

impl From<MessageSource> for MessageDestination {
    fn from(source: MessageSource) -> Self {
        match source {
            MessageSource::Agent(id) => MessageDestination::Agent(id),
            MessageSource::Group(id) => MessageDestination::Group(id),
            MessageSource::Swarm(id) => MessageDestination::Swarm(id),
            MessageSource::Hive => MessageDestination::Hive,
            MessageSource::System(_) => MessageDestination::Hive,
            MessageSource::External(_) => MessageDestination::Hive,
        }
    }
}

/// Envelope for events.
pub type EventEnvelope = Envelope<EventPayload>;

/// Envelope for commands.
pub type CommandEnvelope = Envelope<CommandPayload>;

/// Envelope for queries.
pub type QueryEnvelope = Envelope<QueryPayload>;

/// Event payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_category")]
pub enum EventPayload {
    Agent(sena_core::event::AgentEvent),
    Task(sena_core::event::TaskEvent),
    Group(sena_core::event::GroupEvent),
    Help(sena_core::event::HelpEvent),
    Handoff(sena_core::event::HandoffEvent),
    Communication(sena_core::event::CommunicationEvent),
    Resource(sena_core::event::ResourceEvent),
    Knowledge(sena_core::event::KnowledgeEvent),
    Strategy(sena_core::event::StrategyEvent),
    Experience(sena_core::event::ExperienceEvent),
}

/// Command payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "command_category")]
pub enum CommandPayload {
    Agent(sena_core::command::AgentCommand),
    Group(sena_core::command::GroupCommand),
    Hive(sena_core::command::HiveCommand),
}

/// Query payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "query_type")]
pub enum QueryPayload {
    AgentState { agent_id: AgentId },
    GroupState { group_id: GroupId },
    SwarmState { swarm_id: SwarmId },
    HiveState,
    TaskStatus { task_id: TaskId },
    KnowledgeSearch { query: KnowledgeQuery },
    CapabilityQuery { agent_id: AgentId, capabilities: Vec<sena_core::capability::Capability> },
    ResourceAvailability { item: sena_core::event::ItemIdentifier, group_id: Option<GroupId> },
    SystemHealth,
    Custom { query_type: String, parameters: serde_json::Value },
}

/// Knowledge query.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeQuery {
    pub query_text: String,
    pub context: Option<serde_json::Value>,
    pub filters: KnowledgeQueryFilters,
    pub limit: usize,
    pub min_confidence: f32,
}

/// Knowledge query filters.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KnowledgeQueryFilters {
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub source_agents: Vec<AgentId>,
    pub source_groups: Vec<GroupId>,
    pub min_trust: f32,
    pub max_age_ms: Option<u64>,
    pub validation_status: Vec<sena_core::event::KnowledgeStatus>,
}

/// Query response payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "response_type")]
pub enum QueryResponsePayload {
    AgentState(sena_core::state::AgentLocalState),
    GroupState(sena_core::state::GroupState),
    SwarmState(sena_core::state::SwarmState),
    HiveState(sena_core::state::HiveState),
    TaskStatus { task_id: TaskId, status: sena_core::identity::TaskStatus },
    KnowledgeResults(Vec<sena_core::state::KnowledgeEntry>),
    CapabilityProfile(sena_core::capability::CapabilityProfile),
    ResourceAvailability { item: sena_core::event::ItemIdentifier, available: u32 },
    SystemHealth(sena_core::state::SystemHealth),
    Custom { response_type: String, data: serde_json::Value },
    Error { code: String, message: String },
}

/// Protocol handshake.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Handshake {
    pub client_id: String,
    pub client_version: String,
    pub supported_protocol_versions: Vec<u32>,
    pub capabilities: Vec<String>,
    pub auth_token: Option<String>,
}

/// Handshake acknowledgment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandshakeAck {
    pub server_id: String,
    pub server_version: String,
    pub negotiated_protocol_version: u32,
    pub supported_features: Vec<String>,
    pub session_id: Uuid,
    pub heartbeat_interval_ms: u64,
}

/// Protocol error.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolError {
    pub code: ProtocolErrorCode,
    pub message: String,
    pub details: Option<serde_json::Value>,
    pub recoverable: bool,
}

/// Protocol error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProtocolErrorCode {
    InvalidVersion,
    InvalidMessageFormat,
    UnknownMessageType,
    AuthenticationFailed,
    AuthorizationFailed,
    RateLimited,
    MessageTooLarge,
    CompressionNotSupported,
    EncryptionNotSupported,
    MessageExpired,
    DestinationUnreachable,
    InternalError,
    NotImplemented,
    ProtocolViolation,
}