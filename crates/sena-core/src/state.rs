//! Shared agent and inventory state contracts.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::event::{ItemIdentifier, WorldPosition};
use crate::identity::{AgentId, TaskId};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentStatus {
    #[default]
    Created,
    Initializing,
    Connecting,
    Connected,
    Active,
    Recovering,
    Suspended,
    Stopping,
    Stopped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InventorySlot {
    pub index: u16,
    pub item: Option<ItemIdentifier>,
    pub count: u32,
}

impl InventorySlot {
    pub fn empty(index: u16) -> Self {
        Self {
            index,
            item: None,
            count: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.item.is_none() || self.count == 0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InventoryState {
    pub slots: Vec<InventorySlot>,
}

impl InventoryState {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn used_slots(&self) -> usize {
        self.slots.iter().filter(|slot| !slot.is_empty()).count()
    }

    pub fn total_count(&self, item: &ItemIdentifier) -> u32 {
        self.slots
            .iter()
            .filter(|slot| slot.item.as_ref() == Some(item))
            .map(|slot| slot.count)
            .sum()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EquipmentState {
    pub main_hand: Option<ItemIdentifier>,
    pub off_hand: Option<ItemIdentifier>,
    pub helmet: Option<ItemIdentifier>,
    pub chestplate: Option<ItemIdentifier>,
    pub leggings: Option<ItemIdentifier>,
    pub boots: Option<ItemIdentifier>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HealthState {
    pub current: f32,
    pub max: f32,
}

impl Default for HealthState {
    fn default() -> Self {
        Self {
            current: 20.0,
            max: 20.0,
        }
    }
}

impl HealthState {
    pub fn new(current: f32, max: f32) -> Self {
        Self { current, max }
    }

    pub fn fraction(&self) -> f32 {
        if self.max <= 0.0 {
            0.0
        } else {
            (self.current / self.max).clamp(0.0, 1.0)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentState {
    pub agent_id: AgentId,
    pub status: AgentStatus,
    pub position: WorldPosition,
    pub health: HealthState,
    pub hunger: f32,
    pub inventory: InventoryState,
    pub equipment: EquipmentState,
    pub current_task: Option<TaskId>,
    pub last_observation: Option<DateTime<Utc>>,
}

impl AgentState {
    pub fn new(agent_id: AgentId) -> Self {
        Self {
            agent_id,
            status: AgentStatus::Created,
            position: WorldPosition::default(),
            health: HealthState::default(),
            hunger: 20.0,
            inventory: InventoryState::default(),
            equipment: EquipmentState::default(),
            current_task: None,
            last_observation: None,
        }
    }
}
