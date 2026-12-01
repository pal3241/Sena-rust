//! Experience recorder for agent learning.

use std::collections::VecDeque;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, ExperienceId, TaskId, GroupId};
use sena_core::capability::Capability;
use sena_core::event::WorldPosition;
use sena_core::error::CoreError;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Experience recorder for capturing agent experiences.
pub struct ExperienceRecorder {
    buffer: Arc<RwLock<VecDeque<ExperienceRecord>>>,
    batch_size: usize,
    flush_interval: std::time::Duration,
    last_flush: Arc<RwLock<DateTime<Utc>>>,
}

/// Experience record.
#[derive(Debug, Clone)]
pub struct ExperienceRecord {
    pub experience_id: ExperienceId,
    pub agent_id: AgentId,
    pub group_id: Option<GroupId>,
    pub task_id: Option<TaskId>,
    pub event_type: ExperienceEventType,
    pub timestamp: DateTime<Utc>,
    pub context: ExperienceContext,
    pub action: Option<ActionRecord>,
    pub outcome: ExperienceOutcome,
}

/// Experience event type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExperienceEventType {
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
    Custom,
}

/// Experience context.
#[derive(Debug, Clone)]
pub struct ExperienceContext {
    pub position: WorldPosition,
    pub health: f32,
    pub hunger: f32,
    pub inventory_fullness: f32,
    pub nearby_threats: u32,
    pub active_task: Option<String>,
    pub equipment_state: EquipmentStateSnapshot,
}

/// Equipment state snapshot.
#[derive(Debug, Clone, Default)]
pub struct EquipmentStateSnapshot {
    pub armor_durability_avg: Option<f32>,
    pub weapon_durability: Option<f32>,
    pub tool_durability: Option<f32>,
}

/// Action record.
#[derive(Debug, Clone)]
pub struct ActionRecord {
    pub action_type: String,
    pub action_id: String,
    pub target: Option<String>,
    pub duration_ms: u64,
    pub preconditions: Vec<String>,
}

/// Experience outcome.
#[derive(Debug, Clone)]
pub struct ExperienceOutcome {
    pub success: bool,
    pub reward: f32,
    pub cost: f32,
    pub risk_realized: f32,
    pub details: String,
    pub state_changes: Vec<StateChange>,
}

/// State change.
#[derive(Debug, Clone)]
pub struct StateChange {
    pub property: String,
    pub old_value: serde_json::Value,
    pub new_value: serde_json::Value,
}

impl ExperienceRecorder {
    pub fn new() -> Self {
        Self {
            buffer: Arc::new(RwLock::new(VecDeque::new())),
            batch_size: 100,
            flush_interval: std::time::Duration::from_secs(5),
            last_flush: Arc::new(RwLock::new(Utc::now())),
        }
    }

    pub fn with_config(mut self, batch_size: usize, flush_interval: std::time::Duration) -> Self {
        self.batch_size = batch_size;
        self.flush_interval = flush_interval;
        self
    }

    /// Record an action experience.
    pub async fn record_action(
        &self,
        agent_id: AgentId,
        action: &str,
        result: &ActionResult,
    ) -> Result<(), CoreError> {
        let record = ExperienceRecord {
            experience_id: ExperienceId::new(),
            agent_id,
            group_id: None,
            task_id: None,
            event_type: ExperienceEventType::ActionExecution,
            timestamp: Utc::now(),
            context: ExperienceContext {
                position: WorldPosition::default(),
                health: 0.0,
                hunger: 0.0,
                inventory_fullness: 0.0,
                nearby_threats: 0,
                active_task: None,
                equipment_state: EquipmentStateSnapshot::default(),
            },
            action: Some(ActionRecord {
                action_type: action.to_string(),
                action_id: Uuid::new_v4().to_string(),
                target: None,
                duration_ms: 0,
                preconditions: Vec::new(),
            }),
            outcome: ExperienceOutcome {
                success: result.success,
                reward: if result.success { 1.0 } else { -1.0 },
                cost: 0.1,
                risk_realized: if result.success { 0.0 } else { 0.5 },
                details: result.message.clone(),
                state_changes: result.state_changes.clone(),
            },
        };

        self.add_record(record).await;
        Ok(())
    }

    /// Record a generic experience.
    pub async fn record(&self, record: ExperienceRecord) {
        self.add_record(record).await;
    }

    async fn add_record(&self, record: ExperienceRecord) {
        let mut buffer = self.buffer.write();
        buffer.push_back(record);

        // Check if we should flush
        if buffer.len() >= self.batch_size {
            drop(buffer);
            self.flush().await;
        }
    }

    /// Flush experiences to storage.
    pub async fn flush(&self) {
        let mut buffer = self.buffer.write();
        let experiences: Vec<_> = buffer.drain(..).collect();
        drop(buffer);

        if !experiences.is_empty() {
            // In real implementation, this would write to storage
            tracing::debug!("Flushing {} experiences to storage", experiences.len());
            *self.last_flush.write() = Utc::now();
        }
    }

    /// Get buffered experiences.
    pub fn buffered(&self) -> Vec<ExperienceRecord> {
        self.buffer.read().iter().cloned().collect()
    }

    /// Get buffer size.
    pub fn buffer_size(&self) -> usize {
        self.buffer.read().len()
    }
}

impl Default for ExperienceRecorder {
    fn default() -> Self {
        Self::new()
    }
}

/// Action result (re-export for convenience).
#[derive(Debug, Clone)]
pub struct ActionResult {
    pub success: bool,
    pub message: String,
    pub state_changes: Vec<StateChange>,
}