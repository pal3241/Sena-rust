//! Event definitions for the Sena event-driven architecture.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::identity::*;
use crate::capability::Capability;
use chrono::{DateTime, Utc};

/// Schema version for event serialization compatibility.
pub const EVENT_SCHEMA_VERSION: u32 = 1;

/// Base event structure that all events extend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventBase {
    pub event_id: Uuid,
    pub event_type: String,
    pub timestamp: DateTime<Utc>,
    pub source: EventSource,
    pub schema_version: u32,
    pub correlation_id: Option<CorrelationId>,
    pub tags: HashMap<String, String>,
}

impl EventBase {
    pub fn new(event_type: impl Into<String>, source: EventSource) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            event_type: event_type.into(),
            timestamp: Utc::now(),
            source,
            schema_version: EVENT_SCHEMA_VERSION,
            correlation_id: None,
            tags: HashMap::new(),
        }
    }

    pub fn with_correlation(mut self, correlation_id: CorrelationId) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }

    pub fn with_tag(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.tags.insert(key.into(), value.into());
        self
    }
}

/// Source of an event.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventSource {
    Agent(AgentId),
    Group(GroupId),
    Swarm(SwarmId),
    Hive,
    System(String),
    External(String),
}

impl std::fmt::Display for EventSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Agent(id) => write!(f, "agent({})", id),
            Self::Group(id) => write!(f, "group({})", id),
            Self::Swarm(id) => write!(f, "swarm({})", id),
            Self::Hive => write!(f, "hive"),
            Self::System(name) => write!(f, "system({})", name),
            Self::External(name) => write!(f, "external({})", name),
        }
    }
}

/// Agent lifecycle events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentEvent {
    /// Agent has been created
    Created(AgentCreated),
    /// Agent is initializing
    Initializing(AgentInitializing),
    /// Agent is connecting to server
    Connecting(AgentConnecting),
    /// Agent has connected to server
    Connected(AgentConnected),
    /// Agent is now active
    Activated(AgentActivated),
    /// Agent has been suspended
    Suspended(AgentSuspended),
    /// Agent is reconnecting
    Reconnecting(AgentReconnecting),
    /// Agent is stopping
    Stopping(AgentStopping),
    /// Agent has stopped
    Stopped(AgentStopped),
    /// Agent has failed
    Failed(AgentFailed),
    /// Agent is recovering
    Recovering(AgentRecovering),
    /// Agent joined a group
    JoinedGroup(AgentJoinedGroup),
    /// Agent left a group
    LeftGroup(AgentLeftGroup),
    /// Agent changed role
    RoleChanged(AgentRoleChanged),
    /// Agent capabilities updated
    CapabilitiesUpdated(AgentCapabilitiesUpdated),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentCreated {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub runtime_id: RuntimeId,
    pub server_id: ServerId,
    pub initial_capabilities: Vec<Capability>,
    pub initial_role: crate::identity::AgentRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInitializing {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub stage: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConnecting {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub server_address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConnected {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub server_id: ServerId,
    pub ping_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentActivated {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub assigned_groups: Vec<GroupId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSuspended {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentReconnecting {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub attempt: u32,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStopping {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStopped {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub graceful: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentFailed {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub error: String,
    pub recoverable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRecovering {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub from_state: crate::identity::AgentStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentJoinedGroup {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub group_id: GroupId,
    pub role: crate::identity::AgentRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentLeftGroup {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub group_id: GroupId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRoleChanged {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub group_id: GroupId,
    pub old_role: crate::identity::AgentRole,
    pub new_role: crate::identity::AgentRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentCapabilitiesUpdated {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub added: Vec<Capability>,
    pub removed: Vec<Capability>,
    pub updated: Vec<(Capability, crate::capability::Proficiency)>,
}

/// Task lifecycle events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskEvent {
    Created(TaskCreated),
    Assigned(TaskAssigned),
    Started(TaskStarted),
    Progress(TaskProgress),
    Blocked(TaskBlocked),
    Unblocked(TaskUnblocked),
    HandoffRequested(TaskHandoffRequested),
    HandoffAccepted(TaskHandoffAccepted),
    HandoffCompleted(TaskHandoffCompleted),
    Completed(TaskCompleted),
    Failed(TaskFailed),
    Cancelled(TaskCancelled),
    DependencyAdded(TaskDependencyAdded),
    DependencyResolved(TaskDependencyResolved),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskCreated {
    pub base: EventBase,
    pub task_id: TaskId,
    pub parent_id: Option<TaskId>,
    pub objective: String,
    pub priority: crate::identity::Priority,
    pub owner: crate::identity::TaskOwner,
    pub required_capabilities: Vec<Capability>,
    pub location: Option<WorldPosition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskAssigned {
    pub base: EventBase,
    pub task_id: TaskId,
    pub agent_id: AgentId,
    pub previous_owner: Option<crate::identity::TaskOwner>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStarted {
    pub base: EventBase,
    pub task_id: TaskId,
    pub agent_id: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskProgress {
    pub base: EventBase,
    pub task_id: TaskId,
    pub agent_id: AgentId,
    pub progress: f32,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskBlocked {
    pub base: EventBase,
    pub task_id: TaskId,
    pub agent_id: AgentId,
    pub reason: String,
    pub blocking_task_ids: Vec<TaskId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskUnblocked {
    pub base: EventBase,
    pub task_id: TaskId,
    pub agent_id: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskHandoffRequested {
    pub base: EventBase,
    pub task_id: TaskId,
    pub from_agent: AgentId,
    pub to_agent: Option<AgentId>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskHandoffAccepted {
    pub base: EventBase,
    pub task_id: TaskId,
    pub from_agent: AgentId,
    pub to_agent: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskHandoffCompleted {
    pub base: EventBase,
    pub task_id: TaskId,
    pub new_owner: AgentId,
    pub context_transferred: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskCompleted {
    pub base: EventBase,
    pub task_id: TaskId,
    pub agent_id: AgentId,
    pub result: TaskResult,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskFailed {
    pub base: EventBase,
    pub task_id: TaskId,
    pub agent_id: AgentId,
    pub error: String,
    pub recoverable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskCancelled {
    pub base: EventBase,
    pub task_id: TaskId,
    pub reason: String,
    pub cancelled_by: EventSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskDependencyAdded {
    pub base: EventBase,
    pub task_id: TaskId,
    pub dependency_id: TaskId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskDependencyResolved {
    pub base: EventBase,
    pub task_id: TaskId,
    pub dependency_id: TaskId,
}

/// Task execution result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaskResult {
    Success,
    PartialSuccess,
    Failed,
    TimedOut,
    Cancelled,
    RejectedByPolicy,
}

/// Group events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GroupEvent {
    Created(GroupCreated),
    Disbanded(GroupDisbanded),
    ObjectiveAssigned(GroupObjectiveAssigned),
    ObjectiveCompleted(GroupObjectiveCompleted),
    MemberJoined(GroupMemberJoined),
    MemberLeft(GroupMemberLeft),
    MemberFailed(GroupMemberFailed),
    StatusChanged(GroupStatusChanged),
    TaskCreated(GroupTaskCreated),
    TaskCompleted(GroupTaskCompleted),
    ResourceRequested(GroupResourceRequested),
    ResourceDelivered(GroupResourceDelivered),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupCreated {
    pub base: EventBase,
    pub group_id: GroupId,
    pub group_type: crate::identity::GroupType,
    pub name: String,
    pub initial_members: Vec<AgentId>,
    pub objective: Option<TaskId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupDisbanded {
    pub base: EventBase,
    pub group_id: GroupId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupObjectiveAssigned {
    pub base: EventBase,
    pub group_id: GroupId,
    pub task_id: TaskId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupObjectiveCompleted {
    pub base: EventBase,
    pub group_id: GroupId,
    pub task_id: TaskId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMemberJoined {
    pub base: EventBase,
    pub group_id: GroupId,
    pub agent_id: AgentId,
    pub role: crate::identity::AgentRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMemberLeft {
    pub base: EventBase,
    pub group_id: GroupId,
    pub agent_id: AgentId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMemberFailed {
    pub base: EventBase,
    pub group_id: GroupId,
    pub agent_id: AgentId,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupStatusChanged {
    pub base: EventBase,
    pub group_id: GroupId,
    pub old_status: crate::identity::GroupStatus,
    pub new_status: crate::identity::GroupStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupTaskCreated {
    pub base: EventBase,
    pub group_id: GroupId,
    pub task_id: TaskId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupTaskCompleted {
    pub base: EventBase,
    pub group_id: GroupId,
    pub task_id: TaskId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupResourceRequested {
    pub base: EventBase,
    pub group_id: GroupId,
    pub requester: AgentId,
    pub item: ItemIdentifier,
    pub amount: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupResourceDelivered {
    pub base: EventBase,
    pub group_id: GroupId,
    pub from_agent: AgentId,
    pub to_agent: AgentId,
    pub item: ItemIdentifier,
    pub amount: u32,
}

/// Help & Assistance events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HelpEvent {
    Requested(HelpRequested),
    Accepted(HelpAccepted),
    Rejected(HelpRejected),
    Started(HelpStarted),
    Completed(HelpCompleted),
    Failed(HelpFailed),
    Cancelled(HelpCancelled),
    Expired(HelpExpired),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpRequested {
    pub base: EventBase,
    pub request_id: HelpRequestId,
    pub requester: AgentId,
    pub group_id: Option<GroupId>,
    pub help_type: HelpType,
    pub description: String,
    pub location: WorldPosition,
    pub urgency: Urgency,
    pub required_capabilities: Vec<Capability>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpAccepted {
    pub base: EventBase,
    pub request_id: HelpRequestId,
    pub helper: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpRejected {
    pub base: EventBase,
    pub request_id: HelpRequestId,
    pub agent_id: AgentId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpStarted {
    pub base: EventBase,
    pub request_id: HelpRequestId,
    pub helper: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpCompleted {
    pub base: EventBase,
    pub request_id: HelpRequestId,
    pub helper: AgentId,
    pub success: bool,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpFailed {
    pub base: EventBase,
    pub request_id: HelpRequestId,
    pub helper: AgentId,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpCancelled {
    pub base: EventBase,
    pub request_id: HelpRequestId,
    pub cancelled_by: EventSource,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpExpired {
    pub base: EventBase,
    pub request_id: HelpRequestId,
}

/// Help request types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HelpType {
    CombatSupport,
    ResourceDelivery,
    InventoryTransfer,
    NavigationSupport,
    Rescue,
    Repair,
    ConstructionSupport,
    MedicalSupport,
    GeneralSupport,
}

impl std::fmt::Display for HelpType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CombatSupport => write!(f, "combat_support"),
            Self::ResourceDelivery => write!(f, "resource_delivery"),
            Self::InventoryTransfer => write!(f, "inventory_transfer"),
            Self::NavigationSupport => write!(f, "navigation_support"),
            Self::Rescue => write!(f, "rescue"),
            Self::Repair => write!(f, "repair"),
            Self::ConstructionSupport => write!(f, "construction_support"),
            Self::MedicalSupport => write!(f, "medical_support"),
            Self::GeneralSupport => write!(f, "general_support"),
        }
    }
}

/// Urgency levels for help requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Urgency {
    Low = 1,
    Normal = 2,
    High = 3,
    Critical = 4,
    Emergency = 5,
}

impl Default for Urgency {
    fn default() -> Self {
        Self::Normal
    }
}

/// Handoff events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HandoffEvent {
    Requested(HandoffRequested),
    Offered(HandoffOffered),
    Accepted(HandoffAccepted),
    Rejected(HandoffRejected),
    Transferred(HandoffTransferred),
    Completed(HandoffCompleted),
    Failed(HandoffFailed),
    RolledBack(HandoffRolledBack),
    Expired(HandoffExpired),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffRequested {
    pub base: EventBase,
    pub handoff_id: HandoffId,
    pub task_id: TaskId,
    pub from_agent: AgentId,
    pub to_agent: Option<AgentId>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffOffered {
    pub base: EventBase,
    pub handoff_id: HandoffId,
    pub task_id: TaskId,
    pub from_agent: AgentId,
    pub to_agent: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffAccepted {
    pub base: EventBase,
    pub handoff_id: HandoffId,
    pub to_agent: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffRejected {
    pub base: EventBase,
    pub handoff_id: HandoffId,
    pub to_agent: AgentId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffTransferred {
    pub base: EventBase,
    pub handoff_id: HandoffId,
    pub task_id: TaskId,
    pub from_agent: AgentId,
    pub to_agent: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffCompleted {
    pub base: EventBase,
    pub handoff_id: HandoffId,
    pub task_id: TaskId,
    pub new_owner: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffFailed {
    pub base: EventBase,
    pub handoff_id: HandoffId,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffRolledBack {
    pub base: EventBase,
    pub handoff_id: HandoffId,
    pub task_id: TaskId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffExpired {
    pub base: EventBase,
    pub handoff_id: HandoffId,
}

/// Communication events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommunicationEvent {
    MessageSent(MessageSent),
    MessageDelivered(MessageDelivered),
    MessageFailed(MessageFailed),
    BroadcastSent(BroadcastSent),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageSent {
    pub base: EventBase,
    pub message_id: MessageId,
    pub sender: AgentId,
    pub target: MessageTarget,
    pub message_type: MessageType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageDelivered {
    pub base: EventBase,
    pub message_id: MessageId,
    pub recipient: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageFailed {
    pub base: EventBase,
    pub message_id: MessageId,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastSent {
    pub base: EventBase,
    pub message_id: MessageId,
    pub sender: AgentId,
    pub target: MessageTarget,
    pub recipient_count: usize,
}

/// Message target.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MessageTarget {
    Individual(AgentId),
    Group(GroupId),
    Swarm(SwarmId),
    Hive,
    Broadcast,
}

/// Message type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MessageType {
    StatusUpdate,
    TaskAssignment,
    TaskCompleted,
    HelpRequest,
    HelpResponse,
    HandoffRequest,
    HandoffResponse,
    ResourceRequest,
    ResourceOffer,
    DangerAlert,
    DiscoveryReport,
    GroupEvent,
    Custom(u32),
}

/// Resource events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResourceEvent {
    Requested(ResourceRequested),
    Reserved(ResourceReserved),
    TransferStarted(TransferStarted),
    TransferCompleted(TransferCompleted),
    TransferFailed(TransferFailed),
    InventoryUpdated(InventoryUpdated),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceRequested {
    pub base: EventBase,
    pub requester: AgentId,
    pub item: ItemIdentifier,
    pub amount: u32,
    pub priority: crate::identity::Priority,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceReserved {
    pub base: EventBase,
    pub reservation_id: Uuid,
    pub item: ItemIdentifier,
    pub amount: u32,
    pub reserved_for: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferStarted {
    pub base: EventBase,
    pub transfer_id: TransferId,
    pub from_agent: AgentId,
    pub to_agent: AgentId,
    pub item: ItemIdentifier,
    pub amount: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferCompleted {
    pub base: EventBase,
    pub transfer_id: TransferId,
    pub from_agent: AgentId,
    pub to_agent: AgentId,
    pub item: ItemIdentifier,
    pub amount: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferFailed {
    pub base: EventBase,
    pub transfer_id: TransferId,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryUpdated {
    pub base: EventBase,
    pub agent_id: AgentId,
    pub changes: Vec<InventoryChange>,
}

/// Inventory change record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryChange {
    pub item: ItemIdentifier,
    pub delta: i32,
    pub reason: String,
}

/// Item identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemIdentifier {
    pub namespace: String,
    pub path: String,
    pub variant: Option<String>,
}

impl ItemIdentifier {
    pub fn new(namespace: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            namespace: namespace.into(),
            path: path.into(),
            variant: None,
        }
    }

    pub fn with_variant(mut self, variant: impl Into<String>) -> Self {
        self.variant = Some(variant.into());
        self
    }

    pub fn minecraft(path: impl Into<String>) -> Self {
        Self::new("minecraft", path)
    }
}

impl std::fmt::Display for ItemIdentifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(variant) = &self.variant {
            write!(f, "{}:{}[{}]", self.namespace, self.path, variant)
        } else {
            write!(f, "{}:{}", self.namespace, self.path)
        }
    }
}

/// World position.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WorldPosition {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub dimension: Dimension,
}

impl WorldPosition {
    pub fn new(x: f64, y: f64, z: f64, dimension: Dimension) -> Self {
        Self { x, y, z, dimension }
    }

    pub fn overworld(x: f64, y: f64, z: f64) -> Self {
        Self::new(x, y, z, Dimension::Overworld)
    }

    pub fn distance_to(&self, other: &WorldPosition) -> f64 {
        if self.dimension != other.dimension {
            return f64::INFINITY;
        }
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

impl Default for WorldPosition {
    fn default() -> Self {
        Self::overworld(0.0, 64.0, 0.0)
    }
}

/// Minecraft dimension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dimension {
    Overworld,
    Nether,
    End,
    Custom(String),
}

impl std::fmt::Display for Dimension {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Overworld => write!(f, "overworld"),
            Self::Nether => write!(f, "nether"),
            Self::End => write!(f, "end"),
            Self::Custom(name) => write!(f, "custom({})", name),
        }
    }
}

/// Knowledge events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KnowledgeEvent {
    CandidateCreated(KnowledgeCandidateCreated),
    Observed(KnowledgeObserved),
    Validated(KnowledgeValidated),
    Promoted(KnowledgePromoted),
    Rejected(KnowledgeRejected),
    Quarantined(KnowledgeQuarantined),
    Revoked(KnowledgeRevoked),
    Shared(KnowledgeShared),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeCandidateCreated {
    pub base: EventBase,
    pub knowledge_id: KnowledgeId,
    pub source_experiences: Vec<ExperienceId>,
    pub description: String,
    pub confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeObserved {
    pub base: EventBase,
    pub knowledge_id: KnowledgeId,
    pub agent_id: AgentId,
    pub context: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeValidated {
    pub base: EventBase,
    pub knowledge_id: KnowledgeId,
    pub validator: EventSource,
    pub evidence_quality: f32,
    pub new_status: KnowledgeStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgePromoted {
    pub base: EventBase,
    pub knowledge_id: KnowledgeId,
    pub from_level: MemoryLevel,
    pub to_level: MemoryLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeRejected {
    pub base: EventBase,
    pub knowledge_id: KnowledgeId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeQuarantined {
    pub base: EventBase,
    pub knowledge_id: KnowledgeId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeRevoked {
    pub base: EventBase,
    pub knowledge_id: KnowledgeId,
    pub reason: String,
    pub affected_strategies: Vec<StrategyId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeShared {
    pub base: EventBase,
    pub knowledge_id: KnowledgeId,
    pub from_level: MemoryLevel,
    pub to_agents: Vec<AgentId>,
}

/// Knowledge validation status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KnowledgeStatus {
    Unverified,
    Observed,
    Validated,
    Trusted,
    Deprecated,
    Revoked,
    Quarantined,
}

/// Memory hierarchy level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MemoryLevel {
    Agent,
    Group,
    Swarm,
    Global,
}

/// Strategy events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StrategyEvent {
    Created(StrategyCreated),
    Updated(StrategyUpdated),
    Tested(StrategyTested),
    Promoted(StrategyPromoted),
    RolledBack(StrategyRolledBack),
    Deprecated(StrategyDeprecated),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyCreated {
    pub base: EventBase,
    pub strategy_id: StrategyId,
    pub version: u32,
    pub name: String,
    pub conditions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyUpdated {
    pub base: EventBase,
    pub strategy_id: StrategyId,
    pub old_version: u32,
    pub new_version: u32,
    pub changes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyTested {
    pub base: EventBase,
    pub strategy_id: StrategyId,
    pub version: u32,
    pub success_rate: f32,
    pub test_context: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyPromoted {
    pub base: EventBase,
    pub strategy_id: StrategyId,
    pub version: u32,
    pub promoted_to: MemoryLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyRolledBack {
    pub base: EventBase,
    pub strategy_id: StrategyId,
    pub from_version: u32,
    pub to_version: u32,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyDeprecated {
    pub base: EventBase,
    pub strategy_id: StrategyId,
    pub version: u32,
    pub reason: String,
}

/// Experience events.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExperienceEvent {
    Captured(ExperienceCaptured),
    Evaluated(ExperienceEvaluated),
    Archived(ExperienceArchived),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperienceCaptured {
    pub base: EventBase,
    pub experience_id: ExperienceId,
    pub agent_id: AgentId,
    pub group_id: Option<GroupId>,
    pub event_type: ExperienceType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperienceEvaluated {
    pub base: EventBase,
    pub experience_id: ExperienceId,
    pub outcome: ExperienceOutcome,
    pub lessons_learned: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperienceArchived {
    pub base: EventBase,
    pub experience_id: ExperienceId,
    pub reason: String,
}

/// Experience type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExperienceType {
    Perception,
    ActionExecution,
    Combat,
    Navigation,
    InventoryChange,
    PlayerInteraction,
    GroupEvent,
    TaskResult,
    Death,
    WorldDiscovery,
    Custom(u32),
}

/// Experience outcome.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperienceOutcome {
    pub success: bool,
    pub reward: f32,
    pub cost: f32,
    pub risk_realized: f32,
    pub details: String,
}

/// Union of all event types for serialization.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_category")]
pub enum AnyEvent {
    Agent(AgentEvent),
    Task(TaskEvent),
    Group(GroupEvent),
    Help(HelpEvent),
    Handoff(HandoffEvent),
    Communication(CommunicationEvent),
    Resource(ResourceEvent),
    Knowledge(KnowledgeEvent),
    Strategy(StrategyEvent),
    Experience(ExperienceEvent),
}

impl AnyEvent {
    pub fn base(&self) -> &EventBase {
        match self {
            Self::Agent(e) => match e {
                AgentEvent::Created(e) => &e.base,
                AgentEvent::Initializing(e) => &e.base,
                AgentEvent::Connecting(e) => &e.base,
                AgentEvent::Connected(e) => &e.base,
                AgentEvent::Activated(e) => &e.base,
                AgentEvent::Suspended(e) => &e.base,
                AgentEvent::Reconnecting(e) => &e.base,
                AgentEvent::Stopping(e) => &e.base,
                AgentEvent::Stopped(e) => &e.base,
                AgentEvent::Failed(e) => &e.base,
                AgentEvent::Recovering(e) => &e.base,
                AgentEvent::JoinedGroup(e) => &e.base,
                AgentEvent::LeftGroup(e) => &e.base,
                AgentEvent::RoleChanged(e) => &e.base,
                AgentEvent::CapabilitiesUpdated(e) => &e.base,
            },
            Self::Task(e) => match e {
                TaskEvent::Created(e) => &e.base,
                TaskEvent::Assigned(e) => &e.base,
                TaskEvent::Started(e) => &e.base,
                TaskEvent::Progress(e) => &e.base,
                TaskEvent::Blocked(e) => &e.base,
                TaskEvent::Unblocked(e) => &e.base,
                TaskEvent::HandoffRequested(e) => &e.base,
                TaskEvent::HandoffAccepted(e) => &e.base,
                TaskEvent::HandoffCompleted(e) => &e.base,
                TaskEvent::Completed(e) => &e.base,
                TaskEvent::Failed(e) => &e.base,
                TaskEvent::Cancelled(e) => &e.base,
                TaskEvent::DependencyAdded(e) => &e.base,
                TaskEvent::DependencyResolved(e) => &e.base,
            },
            Self::Group(e) => match e {
                GroupEvent::Created(e) => &e.base,
                GroupEvent::Disbanded(e) => &e.base,
                GroupEvent::ObjectiveAssigned(e) => &e.base,
                GroupEvent::ObjectiveCompleted(e) => &e.base,
                GroupEvent::MemberJoined(e) => &e.base,
                GroupEvent::MemberLeft(e) => &e.base,
                GroupEvent::MemberFailed(e) => &e.base,
                GroupEvent::StatusChanged(e) => &e.base,
                GroupEvent::TaskCreated(e) => &e.base,
                GroupEvent::TaskCompleted(e) => &e.base,
                GroupEvent::ResourceRequested(e) => &e.base,
                GroupEvent::ResourceDelivered(e) => &e.base,
            },
            Self::Help(e) => match e {
                HelpEvent::Requested(e) => &e.base,
                HelpEvent::Accepted(e) => &e.base,
                HelpEvent::Rejected(e) => &e.base,
                HelpEvent::Started(e) => &e.base,
                HelpEvent::Completed(e) => &e.base,
                HelpEvent::Failed(e) => &e.base,
                HelpEvent::Cancelled(e) => &e.base,
                HelpEvent::Expired(e) => &e.base,
            },
            Self::Handoff(e) => match e {
                HandoffEvent::Requested(e) => &e.base,
                HandoffEvent::Offered(e) => &e.base,
                HandoffEvent::Accepted(e) => &e.base,
                HandoffEvent::Rejected(e) => &e.base,
                HandoffEvent::Transferred(e) => &e.base,
                HandoffEvent::Completed(e) => &e.base,
                HandoffEvent::Failed(e) => &e.base,
                HandoffEvent::RolledBack(e) => &e.base,
                HandoffEvent::Expired(e) => &e.base,
            },
            Self::Communication(e) => match e {
                CommunicationEvent::MessageSent(e) => &e.base,
                CommunicationEvent::MessageDelivered(e) => &e.base,
                CommunicationEvent::MessageFailed(e) => &e.base,
                CommunicationEvent::BroadcastSent(e) => &e.base,
            },
            Self::Resource(e) => match e {
                ResourceEvent::Requested(e) => &e.base,
                ResourceEvent::Reserved(e) => &e.base,
                ResourceEvent::TransferStarted(e) => &e.base,
                ResourceEvent::TransferCompleted(e) => &e.base,
                ResourceEvent::TransferFailed(e) => &e.base,
                ResourceEvent::InventoryUpdated(e) => &e.base,
            },
            Self::Knowledge(e) => match e {
                KnowledgeEvent::CandidateCreated(e) => &e.base,
                KnowledgeEvent::Observed(e) => &e.base,
                KnowledgeEvent::Validated(e) => &e.base,
                KnowledgeEvent::Promoted(e) => &e.base,
                KnowledgeEvent::Rejected(e) => &e.base,
                KnowledgeEvent::Quarantined(e) => &e.base,
                KnowledgeEvent::Revoked(e) => &e.base,
                KnowledgeEvent::Shared(e) => &e.base,
            },
            Self::Strategy(e) => match e {
                StrategyEvent::Created(e) => &e.base,
                StrategyEvent::Updated(e) => &e.base,
                StrategyEvent::Tested(e) => &e.base,
                StrategyEvent::Promoted(e) => &e.base,
                StrategyEvent::RolledBack(e) => &e.base,
                StrategyEvent::Deprecated(e) => &e.base,
            },
            Self::Experience(e) => match e {
                ExperienceEvent::Captured(e) => &e.base,
                ExperienceEvent::Evaluated(e) => &e.base,
                ExperienceEvent::Archived(e) => &e.base,
            },
        }
    }

    pub fn event_id(&self) -> Uuid {
        self.base().event_id
    }

    pub fn event_type(&self) -> &str {
        &self.base().event_type
    }

    pub fn timestamp(&self) -> DateTime<Utc> {
        self.base().timestamp
    }

    pub fn source(&self) -> &EventSource {
        &self.base().source
    }

    pub fn correlation_id(&self) -> Option<CorrelationId> {
        self.base().correlation_id
    }
}