//! Experience capture system.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{ExperienceId, AgentId, GroupId, TaskId};
use sena_core::event::{ExperienceType, ExperienceOutcome};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;

/// Experience capture manager.
pub struct ExperienceCapture {
    buffer: Arc<RwLock<Vec<ExperienceRecord>>>,
    config: CaptureConfig,
}

/// Capture configuration.
#[derive(Debug, Clone)]
pub struct CaptureConfig {
    pub batch_size: usize,
    pub flush_interval_secs: u64,
    pub auto_flush: bool,
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            batch_size: 100,
            flush_interval_secs: 5,
            auto_flush: true,
        }
    }
}

/// Experience record for capture.
#[derive(Debug, Clone)]
pub struct ExperienceRecord {
    pub experience_id: ExperienceId,
    pub agent_id: AgentId,
    pub group_id: Option<GroupId>,
    pub task_id: Option<TaskId>,
    pub event_type: ExperienceType,
    pub context: CaptureContext,
    pub actions: Vec<ActionRecord>,
    pub outcome: ExperienceOutcome,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub provenance: ExperienceProvenance,
}

/// Capture context.
#[derive(Debug, Clone)]
pub struct CaptureContext {
    pub agent_state: AgentLocalState,
    pub world_state: WorldStateSnapshot,
    pub task_context: Option<TaskContext>,
}

/// World state snapshot.
#[derive(Debug, Clone)]
pub struct WorldStateSnapshot {
    pub nearby_entities: Vec<EntitySnapshot>,
    pub nearby_blocks: Vec<BlockSnapshot>,
    pub time_of_day: u64,
    pub weather: String,
}

/// Entity snapshot.
#[derive(Debug, Clone)]
pub struct EntitySnapshot {
    pub entity_id: u32,
    pub entity_type: String,
    pub position: sena_core::event::WorldPosition,
    pub is_hostile: bool,
}

/// Block snapshot.
#[derive(Debug, Clone)]
pub struct BlockSnapshot {
    pub position: sena_core::event::WorldPosition,
    pub block_type: String,
    pub is_solid: bool,
}

/// Task context.
#[derive(Debug, Clone)]
pub struct TaskContext {
    pub task_id: TaskId,
    pub objective: String,
    pub progress: f32,
}

/// Action record.
#[derive(Debug, Clone)]
pub struct ActionRecord {
    pub action_id: String,
    pub action_type: String,
    pub parameters: serde_json::Value,
    pub duration_ms: u64,
    pub result: ActionResult,
}

/// Action result.
#[derive(Debug, Clone)]
pub struct ActionResult {
    pub success: bool,
    pub state_changes: Vec<StateChange>,
}

/// State change.
#[derive(Debug, Clone)]
pub struct StateChange {
    pub property: String,
    pub old_value: serde_json::Value,
    pub new_value: serde_json::Value,
}

/// Experience provenance.
#[derive(Debug, Clone)]
pub struct ExperienceProvenance {
    pub source_agent: AgentId,
    pub source_type: ProvenanceSource,
    pub confidence: f32,
}

/// Provenance source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProvenanceSource {
    Direct,
    Inferred,
    Shared,
    Learned,
}

impl ExperienceCapture {
    pub fn new(config: CaptureConfig) -> Self {
        Self {
            buffer: Arc::new(RwLock::new(Vec::new())),
            config,
        }
    }

    /// Capture an experience.
    pub async fn capture(
        &self,
        agent_id: AgentId,
        group_id: Option<GroupId>,
        task_id: Option<TaskId>,
        event_type: ExperienceType,
        agent_state: &AgentLocalState,
        actions: Vec<ActionRecord>,
        outcome: ExperienceOutcome,
    ) -> Result<ExperienceId, CoreError> {
        let experience_id = ExperienceId::new();

        let context = CaptureContext {
            agent_state: agent_state.clone(),
            world_state: WorldStateSnapshot {
                nearby_entities: Vec::new(),
                nearby_blocks: Vec::new(),
                time_of_day: 0,
                weather: "clear".to_string(),
            },
            task_context: task_id.map(|tid| TaskContext {
                task_id: tid,
                objective: String::new(),
                progress: 0.0,
            }),
        };

        let record = ExperienceRecord {
            experience_id,
            agent_id,
            group_id,
            task_id,
            event_type,
            context,
            actions,
            outcome,
            timestamp: chrono::Utc::now(),
            provenance: ExperienceProvenance {
                source_agent: agent_id,
                source_type: ProvenanceSource::Direct,
                confidence: 1.0,
            },
        };

        // Add to buffer
        {
            let mut buf = self.buffer.write();
            buf.push(record);

            // Auto-flush if batch size reached
            if self.config.auto_flush && buf.len() >= self.config.batch_size {
                drop(buf);
                self.flush().await?;
            }
        }

        Ok(experience_id)
    }

    /// Flush buffer to storage.
    pub async fn flush(&self) -> Result<usize, CoreError> {
        let records = {
            let mut buf = self.buffer.write();
            let records = buf.drain(..).collect::<Vec<_>>();
            records
        };

        // In real implementation, would write to storage
        // For now, just return count
        Ok(records.len())
    }

    /// Get buffered experiences.
    pub fn buffered(&self) -> Vec<ExperienceRecord> {
        self.buffer.read().clone()
    }
}

impl Default for ExperienceCapture {
    fn default() -> Self {
        Self::new(CaptureConfig::default())
    }
}