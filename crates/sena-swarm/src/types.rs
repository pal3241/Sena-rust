//! Swarm types and data structures.

use sena_core::identity::{SwarmId, GroupId, GroupType, AgentId};
use sena_core::state::{SwarmState, SwarmStatus, SwarmPerformance};
use chrono::{DateTime, Utc};

/// Swarm objective.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmObjective {
    pub objective_id: uuid::Uuid,
    pub description: String,
    pub priority: sena_core::identity::Priority,
    pub target_swarm: SwarmId,
    pub status: ObjectiveStatus,
    pub progress: f32,
    pub created_at: DateTime<Utc>,
    pub deadline: Option<DateTime<Utc>>,
}

/// Objective status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectiveStatus {
    Pending,
    Active,
    Completed,
    Failed,
    Cancelled,
}

/// Swarm configuration for creation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmConfig {
    pub swarm_id: SwarmId,
    pub swarm_type: sena_core::identity::GroupType,
    pub name: String,
    pub capacity: usize,
    pub initial_groups: Vec<GroupConfig>,
}

/// Group configuration for swarm creation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupConfig {
    pub group_type: sena_core::identity::GroupType,
    pub name: String,
    pub min_agents: usize,
    pub max_agents: usize,
    pub required_capabilities: Vec<String>,
}

/// Swarm metrics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmMetrics {
    pub swarm_id: SwarmId,
    pub groups_count: usize,
    pub agents_count: usize,
    pub active_groups: usize,
    pub tasks_completed: u64,
    pub tasks_failed: u64,
    pub avg_task_duration_ms: f64,
    pub efficiency: f32,
    pub timestamp: DateTime<Utc>,
}

/// Swarm event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SwarmEvent {
    SwarmCreated(SwarmCreated),
    SwarmDisbanded(SwarmDisbanded),
    GroupAdded(GroupAddedToSwarm),
    GroupRemoved(GroupRemovedFromSwarm),
    ObjectiveAssigned(ObjectiveAssignedToSwarm),
    ObjectiveCompleted(ObjectiveCompletedBySwarm),
    StatusChanged(SwarmStatusChanged),
}

/// Swarm created event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmCreated {
    pub swarm_id: SwarmId,
    pub swarm_type: sena_core::identity::GroupType,
    pub capacity: usize,
    pub timestamp: DateTime<Utc>,
}

/// Swarm disbanded event.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmDisbanded {
    pub swarm_id: SwarmId,
    pub reason: String,
    pub timestamp: DateTime<Utc>,
}

/// Group added to swarm.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupAddedToSwarm {
    pub swarm_id: SwarmId,
    pub group_id: sena_core::identity::GroupId,
    pub timestamp: DateTime<Utc>,
}

/// Group removed from swarm.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupRemovedFromSwarm {
    pub swarm_id: SwarmId,
    pub group_id: sena_core::identity::GroupId,
    pub reason: String,
    pub timestamp: DateTime<Utc>,
}

/// Objective assigned to swarm.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectiveAssignedToSwarm {
    pub swarm_id: SwarmId,
    pub objective_id: uuid::Uuid,
    pub timestamp: DateTime<Utc>,
}

/// Objective completed by swarm.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectiveCompletedBySwarm {
    pub swarm_id: SwarmId,
    pub objective_id: uuid::Uuid,
    pub timestamp: DateTime<Utc>,
}

/// Swarm status changed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmStatusChanged {
    pub swarm_id: SwarmId,
    pub old_status: SwarmStatus,
    pub new_status: SwarmStatus,
    pub timestamp: DateTime<Utc>,
}