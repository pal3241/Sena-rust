//! Command definitions for the Sena system.
//!
//! Commands are requests for components or agents to perform actions.
//! Unlike events (which state something happened), commands request something to happen.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::identity::*;
use crate::capability::Capability;
use chrono::{DateTime, Utc};

/// Schema version for command serialization.
pub const COMMAND_SCHEMA_VERSION: u32 = 1;

/// Base command structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandBase {
    pub command_id: Uuid,
    pub command_type: String,
    pub timestamp: DateTime<Utc>,
    pub issuer: CommandIssuer,
    pub target: CommandTarget,
    pub schema_version: u32,
    pub correlation_id: Option<CorrelationId>,
    pub timeout_ms: Option<u64>,
    pub priority: CommandPriority,
    pub tags: HashMap<String, String>,
}

impl CommandBase {
    pub fn new(command_type: impl Into<String>, issuer: CommandIssuer, target: CommandTarget) -> Self {
        Self {
            command_id: Uuid::new_v4(),
            command_type: command_type.into(),
            timestamp: Utc::now(),
            issuer,
            target,
            schema_version: COMMAND_SCHEMA_VERSION,
            correlation_id: None,
            timeout_ms: None,
            priority: CommandPriority::Normal,
            tags: HashMap::new(),
        }
    }

    pub fn with_correlation(mut self, correlation_id: CorrelationId) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }

    pub fn with_timeout(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = Some(timeout_ms);
        self
    }

    pub fn with_priority(mut self, priority: CommandPriority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_tag(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.tags.insert(key.into(), value.into());
        self
    }
}

/// Command issuer.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommandIssuer {
    Agent(AgentId),
    Group(GroupId),
    Swarm(SwarmId),
    Hive,
    Human(String),
    System(String),
}

/// Command target.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommandTarget {
    Agent(AgentId),
    Group(GroupId),
    Swarm(SwarmId),
    Hive,
    Broadcast,
}

/// Command priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CommandPriority {
    Low = 1,
    Normal = 2,
    High = 3,
    Critical = 4,
}

impl Default for CommandPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// Agent commands.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentCommand {
    /// Start the agent runtime
    Start(AgentStart),
    /// Stop the agent gracefully
    Stop(AgentStop),
    /// Suspend the agent
    Suspend(AgentSuspend),
    /// Resume a suspended agent
    Resume(AgentResume),
    /// Connect to Minecraft server
    Connect(AgentConnect),
    /// Disconnect from server
    Disconnect(AgentDisconnect),
    /// Assign a task to the agent
    AssignTask(AssignTask),
    /// Cancel current task
    CancelTask(CancelTask),
    /// Request agent to request help
    RequestHelp(RequestHelp),
    /// Request agent to offer help
    OfferHelp(OfferHelp),
    /// Request agent to handoff task
    RequestHandoff(RequestHandoff),
    /// Update agent capabilities
    UpdateCapabilities(UpdateCapabilities),
    /// Change agent role in group
    ChangeRole(ChangeRole),
    /// Send a message
    SendMessage(SendMessage),
    /// Update agent configuration
    UpdateConfig(UpdateAgentConfig),
    /// Emergency stop
    EmergencyStop(EmergencyStop),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStart {
    pub base: CommandBase,
    pub server_address: String,
    pub profile: AgentProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStop {
    pub base: CommandBase,
    pub reason: String,
    pub graceful: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSuspend {
    pub base: CommandBase,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResume {
    pub base: CommandBase,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConnect {
    pub base: CommandBase,
    pub server_address: String,
    pub auth_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentDisconnect {
    pub base: CommandBase,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignTask {
    pub base: CommandBase,
    pub task_id: TaskId,
    pub objective: String,
    pub priority: Priority,
    pub required_capabilities: Vec<Capability>,
    pub location: Option<WorldPosition>,
    pub deadline: Option<DateTime<Utc>>,
    pub context: Option<TaskContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelTask {
    pub base: CommandBase,
    pub task_id: TaskId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestHelp {
    pub base: CommandBase,
    pub help_type: HelpType,
    pub description: String,
    pub location: WorldPosition,
    pub urgency: Urgency,
    pub required_capabilities: Vec<Capability>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfferHelp {
    pub base: CommandBase,
    pub request_id: HelpRequestId,
    pub helper: AgentId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestHandoff {
    pub base: CommandBase,
    pub task_id: TaskId,
    pub target_agent: Option<AgentId>,
    pub reason: String,
    pub context: HandoffContext,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCapabilities {
    pub base: CommandBase,
    pub added: Vec<Capability>,
    pub removed: Vec<Capability>,
    pub updated: Vec<(Capability, crate::capability::Proficiency)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeRole {
    pub base: CommandBase,
    pub group_id: GroupId,
    pub new_role: AgentRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendMessage {
    pub base: CommandBase,
    pub target: MessageTarget,
    pub message_type: MessageType,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAgentConfig {
    pub base: CommandBase,
    pub config: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergencyStop {
    pub base: CommandBase,
    pub reason: String,
}

/// Agent profile for initialization.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentProfile {
    pub agent_id: AgentId,
    pub runtime_id: RuntimeId,
    pub server_id: ServerId,
    pub capabilities: Vec<Capability>,
    pub role: AgentRole,
    pub group_memberships: Vec<GroupId>,
    pub config: serde_json::Value,
}

/// Task context for handoff and continuation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskContext {
    pub progress: f32,
    pub current_location: WorldPosition,
    pub inventory_snapshot: Vec<InventoryItem>,
    pub equipment_state: EquipmentState,
    pub known_obstacles: Vec<String>,
    pub current_risks: Vec<String>,
    pub previous_attempts: Vec<AttemptRecord>,
    pub remaining_subtasks: Vec<Subtask>,
    pub discoveries: Vec<Discovery>,
    pub required_capabilities: Vec<Capability>,
    pub task_version: u64,
}

impl Default for TaskContext {
    fn default() -> Self {
        Self {
            progress: 0.0,
            current_location: WorldPosition::default(),
            inventory_snapshot: Vec::new(),
            equipment_state: EquipmentState::default(),
            known_obstacles: Vec::new(),
            current_risks: Vec::new(),
            previous_attempts: Vec::new(),
            remaining_subtasks: Vec::new(),
            discoveries: Vec::new(),
            required_capabilities: Vec::new(),
            task_version: 1,
        }
    }
}

/// Inventory item for context.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryItem {
    pub item: ItemIdentifier,
    pub count: u32,
    pub slot: Option<u16>,
    pub durability: Option<u16>,
    pub max_durability: Option<u16>,
    pub enchantments: Vec<String>,
}

/// Equipment state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EquipmentState {
    pub helmet: Option<InventoryItem>,
    pub chestplate: Option<InventoryItem>,
    pub leggings: Option<InventoryItem>,
    pub boots: Option<InventoryItem>,
    pub main_hand: Option<InventoryItem>,
    pub off_hand: Option<InventoryItem>,
}

/// Attempt record for task context.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttemptRecord {
    pub strategy: String,
    pub success: bool,
    pub duration_ms: u64,
    pub failure_reason: Option<String>,
    pub lessons: Vec<String>,
}

/// Subtask for task decomposition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subtask {
    pub id: String,
    pub description: String,
    pub required_capabilities: Vec<Capability>,
    pub estimated_duration_ms: u64,
    pub dependencies: Vec<String>,
    pub completed: bool,
}

/// Discovery record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Discovery {
    pub id: String,
    pub description: String,
    pub location: WorldPosition,
    pub discovery_type: DiscoveryType,
    pub confidence: f32,
}

/// Discovery type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiscoveryType {
    Resource,
    Structure,
    Hazard,
    Biome,
    Entity,
    Path,
    Custom,
}

/// Handoff context for task transfer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoffContext {
    pub task_context: TaskContext,
    pub from_agent_state: AgentStateSnapshot,
    pub group_state: Option<GroupStateSnapshot>,
    pub transfer_reason: String,
    pub urgency: Urgency,
}

/// Agent state snapshot for handoff.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStateSnapshot {
    pub agent_id: AgentId,
    pub health: f32,
    pub max_health: f32,
    pub hunger: f32,
    pub max_hunger: f32,
    pub position: WorldPosition,
    pub rotation: (f32, f32),
    pub inventory: Vec<InventoryItem>,
    pub equipment: EquipmentState,
    pub status: AgentStatus,
    pub active_effects: Vec<StatusEffect>,
}

/// Group state snapshot for handoff.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupStateSnapshot {
    pub group_id: GroupId,
    pub members: Vec<AgentId>,
    pub objective: Option<TaskId>,
    pub shared_resources: Vec<SharedResource>,
    pub active_threats: Vec<ThreatInfo>,
}

/// Shared resource in group.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedResource {
    pub item: ItemIdentifier,
    pub total_amount: u32,
    pub reserved_amount: u32,
    pub location: WorldPosition,
}

/// Threat information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreatInfo {
    pub entity_type: String,
    pub position: WorldPosition,
    pub threat_level: ThreatLevel,
    pub distance: f64,
    pub last_seen: DateTime<Utc>,
}

/// Threat level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ThreatLevel {
    None = 0,
    Low = 1,
    Moderate = 2,
    High = 3,
    Critical = 4,
}

/// Status effect.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusEffect {
    pub effect_type: String,
    pub amplifier: u8,
    pub duration_ticks: i32,
    pub ambient: bool,
}

/// Group commands.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GroupCommand {
    CreateGroup(CreateGroup),
    DisbandGroup(DisbandGroup),
    AssignObjective(AssignGroupObjective),
    AddMember(AddGroupMember),
    RemoveMember(RemoveGroupMember),
    ChangeMemberRole(ChangeMemberRole),
    UpdateGroupStatus(UpdateGroupStatus),
    RequestResource(RequestGroupResource),
    BroadcastMessage(BroadcastGroupMessage),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateGroup {
    pub base: CommandBase,
    pub group_type: GroupType,
    pub name: String,
    pub initial_members: Vec<AgentId>,
    pub objective: Option<TaskId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisbandGroup {
    pub base: CommandBase,
    pub group_id: GroupId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignGroupObjective {
    pub base: CommandBase,
    pub group_id: GroupId,
    pub task_id: TaskId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddGroupMember {
    pub base: CommandBase,
    pub group_id: GroupId,
    pub agent_id: AgentId,
    pub role: AgentRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoveGroupMember {
    pub base: CommandBase,
    pub group_id: GroupId,
    pub agent_id: AgentId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeMemberRole {
    pub base: CommandBase,
    pub group_id: GroupId,
    pub agent_id: AgentId,
    pub new_role: AgentRole,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateGroupStatus {
    pub base: CommandBase,
    pub group_id: GroupId,
    pub status: GroupStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestGroupResource {
    pub base: CommandBase,
    pub group_id: GroupId,
    pub requester: AgentId,
    pub item: ItemIdentifier,
    pub amount: u32,
    pub priority: Priority,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastGroupMessage {
    pub base: CommandBase,
    pub group_id: GroupId,
    pub message_type: MessageType,
    pub payload: serde_json::Value,
    pub exclude: Vec<AgentId>,
}

/// Hive commands.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HiveCommand {
    RegisterSwarm(RegisterSwarm),
    UnregisterSwarm(UnregisterSwarm),
    AssignGlobalObjective(AssignGlobalObjective),
    DistributeKnowledge(DistributeKnowledge),
    RevokeKnowledge(RevokeKnowledge),
    UpdateGlobalPolicy(UpdateGlobalPolicy),
    RequestSystemStatus(RequestSystemStatus),
    EmergencyShutdown(EmergencyShutdown),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterSwarm {
    pub base: CommandBase,
    pub swarm_id: SwarmId,
    pub swarm_type: GroupType,
    pub capacity: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnregisterSwarm {
    pub base: CommandBase,
    pub swarm_id: SwarmId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignGlobalObjective {
    pub base: CommandBase,
    pub objective: String,
    pub priority: Priority,
    pub target_swarms: Vec<SwarmId>,
    pub deadline: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributeKnowledge {
    pub base: CommandBase,
    pub knowledge_id: KnowledgeId,
    pub target_level: MemoryLevel,
    pub target_agents: Vec<AgentId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevokeKnowledge {
    pub base: CommandBase,
    pub knowledge_id: KnowledgeId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateGlobalPolicy {
    pub base: CommandBase,
    pub policy_id: String,
    pub policy_data: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestSystemStatus {
    pub base: CommandBase,
    pub include_agents: bool,
    pub include_groups: bool,
    pub include_memory: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergencyShutdown {
    pub base: CommandBase,
    pub reason: String,
    pub graceful: bool,
}

/// Union of all command types.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "command_category")]
pub enum AnyCommand {
    Agent(AgentCommand),
    Group(GroupCommand),
    Hive(HiveCommand),
}

impl AnyCommand {
    pub fn base(&self) -> &CommandBase {
        match self {
            Self::Agent(cmd) => match cmd {
                AgentCommand::Start(c) => &c.base,
                AgentCommand::Stop(c) => &c.base,
                AgentCommand::Suspend(c) => &c.base,
                AgentCommand::Resume(c) => &c.base,
                AgentCommand::Connect(c) => &c.base,
                AgentCommand::Disconnect(c) => &c.base,
                AgentCommand::AssignTask(c) => &c.base,
                AgentCommand::CancelTask(c) => &c.base,
                AgentCommand::RequestHelp(c) => &c.base,
                AgentCommand::OfferHelp(c) => &c.base,
                AgentCommand::RequestHandoff(c) => &c.base,
                AgentCommand::UpdateCapabilities(c) => &c.base,
                AgentCommand::ChangeRole(c) => &c.base,
                AgentCommand::SendMessage(c) => &c.base,
                AgentCommand::UpdateConfig(c) => &c.base,
                AgentCommand::EmergencyStop(c) => &c.base,
            },
            Self::Group(cmd) => match cmd {
                GroupCommand::CreateGroup(c) => &c.base,
                GroupCommand::DisbandGroup(c) => &c.base,
                GroupCommand::AssignObjective(c) => &c.base,
                GroupCommand::AddMember(c) => &c.base,
                GroupCommand::RemoveMember(c) => &c.base,
                GroupCommand::ChangeMemberRole(c) => &c.base,
                GroupCommand::UpdateGroupStatus(c) => &c.base,
                GroupCommand::RequestResource(c) => &c.base,
                GroupCommand::BroadcastMessage(c) => &c.base,
            },
            Self::Hive(cmd) => match cmd {
                HiveCommand::RegisterSwarm(c) => &c.base,
                HiveCommand::UnregisterSwarm(c) => &c.base,
                HiveCommand::AssignGlobalObjective(c) => &c.base,
                HiveCommand::DistributeKnowledge(c) => &c.base,
                HiveCommand::RevokeKnowledge(c) => &c.base,
                HiveCommand::UpdateGlobalPolicy(c) => &c.base,
                HiveCommand::RequestSystemStatus(c) => &c.base,
                HiveCommand::EmergencyShutdown(c) => &c.base,
            },
        }
    }

    pub fn command_id(&self) -> Uuid {
        self.base().command_id
    }

    pub fn command_type(&self) -> &str {
        &self.base().command_type
    }

    pub fn target(&self) -> &CommandTarget {
        &self.base().target
    }

    pub fn issuer(&self) -> &CommandIssuer {
        &self.base().issuer
    }

    pub fn correlation_id(&self) -> Option<CorrelationId> {
        self.base().correlation_id
    }

    pub fn priority(&self) -> CommandPriority {
        self.base().priority
    }
}

/// Command response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResponse {
    pub command_id: Uuid,
    pub success: bool,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
    pub timestamp: DateTime<Utc>,
}

impl CommandResponse {
    pub fn success(command_id: Uuid, result: Option<serde_json::Value>) -> Self {
        Self {
            command_id,
            success: true,
            result,
            error: None,
            timestamp: Utc::now(),
        }
    }

    pub fn failure(command_id: Uuid, error: String) -> Self {
        Self {
            command_id,
            success: false,
            result: None,
            error: Some(error),
            timestamp: Utc::now(),
        }
    }
}