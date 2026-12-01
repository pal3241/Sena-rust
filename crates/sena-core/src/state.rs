//! Shared state contracts for the Sena system.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::identity::*;
use crate::capability::{Capability, CapabilityProfile, Proficiency};
use crate::event::WorldPosition;
use chrono::{DateTime, Utc};

/// Agent local state - the information an agent knows about itself and its immediate surroundings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentLocalState {
    pub agent_id: AgentId,
    pub runtime_id: RuntimeId,
    pub server_id: ServerId,
    pub status: AgentStatus,
    pub role: AgentRole,
    pub group_memberships: Vec<GroupId>,

    // Physical state
    pub position: WorldPosition,
    pub rotation: (f32, f32), // yaw, pitch
    pub velocity: (f64, f64, f64),
    pub on_ground: bool,

    // Vital stats
    pub health: f32,
    pub max_health: f32,
    pub hunger: f32,
    pub max_hunger: f32,
    pub saturation: f32,
    pub oxygen: i32,
    pub max_oxygen: i32,

    // Inventory & equipment
    pub inventory: InventoryState,
    pub equipment: EquipmentState,

    // Capabilities
    pub capabilities: CapabilityProfile,

    // Current task
    pub current_task: Option<TaskId>,
    pub task_progress: f32,

    // Perception
    pub nearby_entities: Vec<EntitySnapshot>,
    pub nearby_blocks: Vec<BlockSnapshot>,
    pub nearby_players: Vec<PlayerSnapshot>,

    // Navigation
    pub navigation_state: NavigationState,

    // Threat assessment
    pub threat_level: ThreatLevel,
    pub active_threats: Vec<ThreatInfo>,

    // Experience
    pub recent_experiences: Vec<ExperienceId>,

    // Timestamps
    pub last_update: DateTime<Utc>,
    pub state_version: u64,
}

impl AgentLocalState {
    pub fn new(agent_id: AgentId, runtime_id: RuntimeId, server_id: ServerId) -> Self {
        Self {
            agent_id,
            runtime_id,
            server_id,
            status: AgentStatus::Created,
            role: AgentRole::None,
            group_memberships: Vec::new(),
            position: WorldPosition::default(),
            rotation: (0.0, 0.0),
            velocity: (0.0, 0.0, 0.0),
            on_ground: true,
            health: 20.0,
            max_health: 20.0,
            hunger: 20.0,
            max_hunger: 20.0,
            saturation: 5.0,
            oxygen: 300,
            max_oxygen: 300,
            inventory: InventoryState::default(),
            equipment: EquipmentState::default(),
            capabilities: CapabilityProfile::default(),
            current_task: None,
            task_progress: 0.0,
            nearby_entities: Vec::new(),
            nearby_blocks: Vec::new(),
            nearby_players: Vec::new(),
            navigation_state: NavigationState::default(),
            threat_level: ThreatLevel::None,
            active_threats: Vec::new(),
            recent_experiences: Vec::new(),
            last_update: Utc::now(),
            state_version: 0,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.health > 0.0
    }

    pub fn health_ratio(&self) -> f32 {
        if self.max_health > 0.0 {
            (self.health / self.max_health).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn hunger_ratio(&self) -> f32 {
        if self.max_hunger > 0.0 {
            (self.hunger / self.max_hunger).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn is_critical_health(&self) -> bool {
        self.health_ratio() < 0.3
    }

    pub fn is_low_hunger(&self) -> bool {
        self.hunger_ratio() < 0.3
    }
}

/// Inventory state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InventoryState {
    pub items: Vec<InventorySlot>,
    pub selected_slot: u16,
    pub max_slots: u16,
}

impl InventoryState {
    pub fn total_count(&self, item: &ItemIdentifier) -> u32 {
        self.items.iter()
            .filter(|slot| slot.item == *item)
            .map(|slot| slot.count)
            .sum()
    }

    pub fn has_item(&self, item: &ItemIdentifier, min_count: u32) -> bool {
        self.total_count(item) >= min_count
    }

    pub fn free_slots(&self) -> u16 {
        self.items.iter().filter(|s| s.is_empty()).count() as u16
    }

    pub fn is_full(&self) -> bool {
        self.free_slots() == 0
    }
}

/// Inventory slot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventorySlot {
    pub slot: u16,
    pub item: Option<ItemIdentifier>,
    pub count: u32,
    pub durability: Option<u16>,
    pub max_durability: Option<u16>,
    pub enchantments: Vec<Enchantment>,
    pub nbt: Option<serde_json::Value>,
}

impl InventorySlot {
    pub fn empty(slot: u16) -> Self {
        Self {
            slot,
            item: None,
            count: 0,
            durability: None,
            max_durability: None,
            enchantments: Vec::new(),
            nbt: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.item.is_none() || self.count == 0
    }
}

/// Enchantment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Enchantment {
    pub id: String,
    pub level: u8,
}

/// Equipment state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EquipmentState {
    pub helmet: Option<InventorySlot>,
    pub chestplate: Option<InventorySlot>,
    pub leggings: Option<InventorySlot>,
    pub boots: Option<InventorySlot>,
    pub main_hand: Option<InventorySlot>,
    pub off_hand: Option<InventorySlot>,
}

impl EquipmentState {
    pub fn armor_durability_avg(&self) -> Option<f32> {
        let pieces = [&self.helmet, &self.chestplate, &self.leggings, &self.boots];
        let mut total = 0.0;
        let mut count = 0;

        for piece in pieces {
            if let Some(slot) = piece {
                if let (Some(dur), Some(max)) = (slot.durability, slot.max_durability) {
                    if max > 0 {
                        total += dur as f32 / max as f32;
                        count += 1;
                    }
                }
            }
        }

        if count > 0 {
            Some(total / count as f32)
        } else {
            None
        }
    }
}

/// Entity snapshot for perception.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitySnapshot {
    pub entity_id: u32,
    pub entity_type: String,
    pub position: WorldPosition,
    pub rotation: (f32, f32),
    pub health: Option<f32>,
    pub max_health: Option<f32>,
    pub is_hostile: bool,
    pub is_player: bool,
    pub is_passive: bool,
    pub metadata: HashMap<String, serde_json::Value>,
    pub distance: f64,
    pub last_seen: DateTime<Utc>,
}

/// Block snapshot for perception.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockSnapshot {
    pub position: WorldPosition,
    pub block_type: String,
    pub block_state: HashMap<String, String>,
    pub is_solid: bool,
    pub is_liquid: bool,
    pub hardness: Option<f32>,
    pub last_seen: DateTime<Utc>,
}

/// Player snapshot for perception.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerSnapshot {
    pub entity_id: u32,
    pub username: String,
    pub position: WorldPosition,
    pub rotation: (f32, f32),
    pub health: f32,
    pub gamemode: GameMode,
    pub is_sneaking: bool,
    pub is_sprinting: bool,
    pub held_item: Option<ItemIdentifier>,
    pub distance: f64,
    pub last_seen: DateTime<Utc>,
    pub trust_level: TrustLevel,
}

/// Game mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameMode {
    Survival,
    Creative,
    Adventure,
    Spectator,
}

/// Trust level for external players.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TrustLevel {
    Unknown = 0,
    Observed = 1,
    Known = 2,
    Trusted = 3,
    Restricted = 4,
    Blocked = 5,
}

/// Navigation state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NavigationState {
    pub current_path: Option<Path>,
    pub path_index: usize,
    pub stuck_count: u32,
    pub last_progress_check: DateTime<Utc>,
    pub target_position: Option<WorldPosition>,
    pub navigation_mode: NavigationMode,
    pub obstacles: Vec<NavigationObstacle>,
}

/// Navigation mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NavigationMode {
    None,
    Walk,
    Sprint,
    Swim,
    Fly,
    Climb,
    Pathfind,
}

/// Path representation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Path {
    pub waypoints: Vec<WorldPosition>,
    pub total_distance: f64,
    pub estimated_time_ms: u64,
    pub created_at: DateTime<Utc>,
}

/// Navigation obstacle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationObstacle {
    pub position: WorldPosition,
    pub obstacle_type: ObstacleType,
    pub severity: f32,
    pub bypassable: bool,
}

/// Obstacle type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ObstacleType {
    Block,
    Liquid,
    Lava,
    Void,
    Entity,
    Boundary,
    Unpathfindable,
}

/// Threat information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreatInfo {
    pub threat_id: String,
    pub entity_type: String,
    pub position: WorldPosition,
    pub distance: f64,
    pub threat_level: ThreatLevel,
    pub attack_range: f64,
    pub movement_speed: f64,
    pub last_seen: DateTime<Utc>,
    pub is_targeting_agent: bool,
}

/// Group state - shared state for group coordination.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupState {
    pub group_id: GroupId,
    pub group_type: GroupType,
    pub name: String,
    pub status: GroupStatus,
    pub leader: Option<AgentId>,
    pub members: Vec<GroupMember>,
    pub objective: Option<TaskId>,
    pub shared_task_board: TaskBoardState,
    pub shared_resources: Vec<SharedResource>,
    pub group_memory: GroupMemoryState,
    pub communication_log: Vec<CommunicationEntry>,
    pub performance_metrics: GroupPerformanceMetrics,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: u64,
}

impl GroupState {
    pub fn new(group_id: GroupId, group_type: GroupType, name: String) -> Self {
        Self {
            group_id,
            group_type,
            name,
            status: GroupStatus::Forming,
            leader: None,
            members: Vec::new(),
            objective: None,
            shared_task_board: TaskBoardState::default(),
            shared_resources: Vec::new(),
            group_memory: GroupMemoryState::default(),
            communication_log: Vec::new(),
            performance_metrics: GroupPerformanceMetrics::default(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            version: 1,
        }
    }

    pub fn active_members(&self) -> Vec<AgentId> {
        self.members.iter()
            .filter(|m| m.status == MemberStatus::Active)
            .map(|m| m.agent_id)
            .collect()
    }

    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    pub fn has_capability(&self, capability: &Capability) -> bool {
        self.members.iter().any(|m| m.capabilities.has(capability))
    }
}

/// Group member state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMember {
    pub agent_id: AgentId,
    pub role: AgentRole,
    pub status: MemberStatus,
    pub capabilities: CapabilityProfile,
    pub current_task: Option<TaskId>,
    pub position: Option<WorldPosition>,
    pub health_ratio: f32,
    pub last_seen: DateTime<Utc>,
    pub join_time: DateTime<Utc>,
    pub contribution_score: f32,
}

/// Member status within group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MemberStatus {
    Active,
    Away,
    Busy,
    InDanger,
    Offline,
    PendingRemoval,
}

/// Task board state for group.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaskBoardState {
    pub tasks: HashMap<TaskId, GroupTaskState>,
    pub dependencies: HashMap<TaskId, Vec<TaskId>>,
    pub available_tasks: Vec<TaskId>,
    pub next_task_id: u64,
}

/// Group task state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupTaskState {
    pub task_id: TaskId,
    pub parent_id: Option<TaskId>,
    pub objective: String,
    pub status: TaskStatus,
    pub priority: Priority,
    pub owner: TaskOwner,
    pub assigned_agent: Option<AgentId>,
    pub required_capabilities: Vec<Capability>,
    pub dependencies: Vec<TaskId>,
    pub location: Option<WorldPosition>,
    pub progress: f32,
    pub version: u64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub assigned_at: Option<DateTime<Utc>>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

/// Shared resource in group.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedResource {
    pub resource_id: Uuid,
    pub item: ItemIdentifier,
    pub total_amount: u32,
    pub available_amount: u32,
    pub reserved: HashMap<AgentId, u32>,
    pub location: WorldPosition,
    pub owner: Option<AgentId>,
}

/// Group memory state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GroupMemoryState {
    pub experiences: Vec<ExperienceId>,
    pub strategies: Vec<StrategyId>,
    pub discoveries: Vec<Discovery>,
    pub lessons_learned: Vec<String>,
    pub coordination_patterns: HashMap<String, f32>,
}

/// Communication entry for group log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunicationEntry {
    pub message_id: MessageId,
    pub sender: AgentId,
    pub target: MessageTarget,
    pub message_type: MessageType,
    pub timestamp: DateTime<Utc>,
    pub delivered: bool,
}

/// Group performance metrics.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GroupPerformanceMetrics {
    pub tasks_completed: u64,
    pub tasks_failed: u64,
    pub avg_task_duration_ms: f64,
    pub assistance_success_rate: f32,
    pub handoff_success_rate: f32,
    pub resource_efficiency: f32,
    pub member_survival_rate: f32,
    pub communication_latency_ms: f64,
    pub coordination_overhead_ms: f64,
}

/// Hive state - global coordination state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HiveState {
    pub swarms: HashMap<SwarmId, SwarmState>,
    pub global_task_network: GlobalTaskNetwork,
    pub global_knowledge: GlobalKnowledgeState,
    pub global_policies: HashMap<String, PolicyState>,
    pub system_health: SystemHealth,
    pub version: u64,
    pub updated_at: DateTime<Utc>,
}

impl Default for HiveState {
    fn default() -> Self {
        Self {
            swarms: HashMap::new(),
            global_task_network: GlobalTaskNetwork::default(),
            global_knowledge: GlobalKnowledgeState::default(),
            global_policies: HashMap::new(),
            system_health: SystemHealth::default(),
            version: 1,
            updated_at: Utc::now(),
        }
    }
}

/// Swarm state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmState {
    pub swarm_id: SwarmId,
    pub swarm_type: GroupType,
    pub groups: Vec<GroupId>,
    pub capacity: usize,
    pub current_objective: Option<String>,
    pub status: SwarmStatus,
    pub performance: SwarmPerformance,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Swarm status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SwarmStatus {
    Forming,
    Active,
    Scaling,
    Draining,
    Disbanding,
}

/// Swarm performance.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SwarmPerformance {
    pub groups_active: usize,
    pub agents_total: usize,
    pub tasks_completed: u64,
    pub efficiency: f32,
}

/// Global task network.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GlobalTaskNetwork {
    pub objectives: Vec<GlobalObjective>,
    pub task_assignments: HashMap<TaskId, SwarmId>,
    pub resource_allocations: HashMap<SwarmId, Vec<ResourceAllocation>>,
}

/// Global objective.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalObjective {
    pub objective_id: Uuid,
    pub description: String,
    pub priority: Priority,
    pub target_swarms: Vec<SwarmId>,
    pub status: ObjectiveStatus,
    pub progress: f32,
    pub created_at: DateTime<Utc>,
    pub deadline: Option<DateTime<Utc>>,
}

/// Objective status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ObjectiveStatus {
    Pending,
    Active,
    Completed,
    Failed,
    Cancelled,
}

/// Resource allocation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceAllocation {
    pub item: ItemIdentifier,
    pub amount: u32,
    pub priority: Priority,
}

/// Global knowledge state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GlobalKnowledgeState {
    pub knowledge_entries: HashMap<KnowledgeId, KnowledgeEntry>,
    pub strategies: HashMap<StrategyId, StrategyEntry>,
    pub validation_queue: Vec<KnowledgeId>,
    pub revoked_knowledge: Vec<KnowledgeId>,
}

/// Knowledge entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeEntry {
    pub knowledge_id: KnowledgeId,
    pub description: String,
    pub status: KnowledgeStatus,
    pub confidence: f32,
    pub trust: f32,
    pub provenance: KnowledgeProvenance,
    pub applicable_conditions: Vec<String>,
    pub known_limitations: Vec<String>,
    pub version: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub validated_by: Vec<EventSource>,
    pub usage_count: u64,
    pub success_count: u64,
}

/// Knowledge provenance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeProvenance {
    pub source_experiences: Vec<ExperienceId>,
    pub source_agents: Vec<AgentId>,
    pub source_groups: Vec<GroupId>,
    pub extraction_method: String,
    pub validation_evidence: Vec<String>,
}

/// Strategy entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyEntry {
    pub strategy_id: StrategyId,
    pub name: String,
    pub version: u32,
    pub description: String,
    pub conditions: Vec<String>,
    pub required_capabilities: Vec<Capability>,
    pub required_resources: Vec<ItemIdentifier>,
    pub expected_outcome: String,
    pub failure_conditions: Vec<String>,
    pub risk_level: RiskLevel,
    pub confidence: f32,
    pub validation_status: StrategyValidationStatus,
    pub performance_history: Vec<StrategyPerformance>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Risk level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RiskLevel {
    None = 0,
    Low = 1,
    Moderate = 2,
    High = 3,
    Critical = 4,
}

/// Strategy validation status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StrategyValidationStatus {
    Untested,
    Testing,
    Validated,
    Approved,
    Deprecated,
    Rejected,
}

/// Strategy performance record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyPerformance {
    pub context: String,
    pub success: bool,
    pub duration_ms: u64,
    pub resource_cost: f32,
    pub risk_realized: f32,
    pub timestamp: DateTime<Utc>,
}

/// Policy state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyState {
    pub policy_id: String,
    pub policy_type: PolicyType,
    pub rules: Vec<PolicyRule>,
    pub version: u32,
    pub enabled: bool,
    pub updated_at: DateTime<Utc>,
}

/// Policy type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PolicyType {
    Safety,
    Behavior,
    Resource,
    Communication,
    Learning,
    Combat,
    Custom,
}

/// Policy rule.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRule {
    pub rule_id: String,
    pub condition: String,
    pub action: PolicyAction,
    pub priority: i32,
}

/// Policy action.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PolicyAction {
    Allow,
    Deny,
    RequireApproval,
    Defer,
    Log,
    Modify(serde_json::Value),
}

/// System health.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SystemHealth {
    pub total_agents: usize,
    pub active_agents: usize,
    pub failed_agents: usize,
    pub total_groups: usize,
    pub active_groups: usize,
    pub memory_usage_mb: f64,
    pub cpu_usage_percent: f32,
    pub avg_decision_latency_ms: f64,
    pub avg_action_latency_ms: f64,
    pub error_rate: f32,
    pub last_check: DateTime<Utc>,
}