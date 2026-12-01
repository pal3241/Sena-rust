//! Experience record management.

use sena_core::identity::{ExperienceId, AgentId, GroupId, TaskId};
use sena_core::event::{ExperienceType, ExperienceOutcome};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;

/// Experience record manager.
pub struct ExperienceRecordManager {
    // Manages experience records
}

impl ExperienceRecordManager {
    pub fn new() -> Self {
        Self {}
    }

    /// Create experience record.
    pub fn create_record(
        &self,
        agent_id: AgentId,
        group_id: Option<GroupId>,
        task_id: Option<TaskId>,
        event_type: ExperienceType,
        agent_state: &AgentLocalState,
        actions: Vec<ActionRecord>,
        outcome: ExperienceOutcome,
    ) -> ExperienceRecord {
        ExperienceRecord {
            experience_id: ExperienceId::new(),
            agent_id,
            group_id,
            task_id,
            event_type,
            context: RecordContext {
                agent_state: agent_state.clone(),
                world_state: WorldSnapshot::from_agent_state(agent_state),
                task_context: task_id.map(|tid| TaskContext {
                    task_id: tid,
                    objective: String::new(),
                    progress: 0.0,
                }),
            },
            actions,
            outcome,
            timestamp: chrono::Utc::now(),
            provenance: ExperienceProvenance {
                source_agent: agent_id,
                source_type: ProvenanceSource::Direct,
                confidence: 1.0,
            },
        }
    }

    /// Validate record.
    pub fn validate(&self, record: &ExperienceRecord) -> Result<(), CoreError> {
        if record.experience_id == ExperienceId::nil() {
            return Err(CoreError::InvalidInput {
                field: "experience_id".to_string(),
                reason: "Experience ID cannot be nil".to_string(),
            });
        }

        if record.agent_id == sena_core::identity::AgentId::nil() {
            return Err(CoreError::InvalidInput {
                field: "agent_id".to_string(),
                reason: "Agent ID cannot be nil".to_string(),
            });
        }

        if record.outcome.reward < -1.0 || record.outcome.reward > 1.0 {
            return Err(CoreError::InvalidInput {
                field: "reward".to_string(),
                reason: "Reward must be between -1.0 and 1.0".to_string(),
            });
        }

        Ok(())
    }

    /// Merge similar records.
    pub fn merge_records(&self, records: Vec<ExperienceRecord>) -> Option<ExperienceRecord> {
        if records.is_empty() {
            return None;
        }

        if records.len() == 1 {
            return Some(records[0].clone());
        }

        // Merge logic would go here
        Some(records[0].clone())
    }
}

/// Experience record.
#[derive(Debug, Clone)]
pub struct ExperienceRecord {
    pub experience_id: ExperienceId,
    pub agent_id: AgentId,
    pub group_id: Option<GroupId>,
    pub task_id: Option<TaskId>,
    pub event_type: sena_core::event::ExperienceType,
    pub context: RecordContext,
    pub actions: Vec<ActionRecord>,
    pub outcome: ExperienceOutcome,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub provenance: ExperienceProvenance,
}

/// Record context.
#[derive(Debug, Clone)]
pub struct RecordContext {
    pub agent_state: sena_core::state::AgentLocalState,
    pub world_state: WorldSnapshot,
    pub task_context: Option<TaskContext>,
}

/// World snapshot.
#[derive(Debug, Clone)]
pub struct WorldSnapshot {
    pub time_of_day: u64,
    pub weather: String,
    pub nearby_entity_count: usize,
    pub nearby_hostile_count: usize,
}

impl WorldSnapshot {
    pub fn from_agent_state(state: &sena_core::state::AgentLocalState) -> Self {
        Self {
            time_of_day: 0,
            weather: "clear".to_string(),
            nearby_entity_count: state.nearby_entities.len(),
            nearby_hostile_count: state.nearby_entities.iter().filter(|e| e.is_hostile).count(),
        }
    }
}

/// Task context.
#[derive(Debug, Clone)]
pub struct TaskContext {
    pub task_id: sena_core::identity::TaskId,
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
    pub source_agent: sena_core::identity::AgentId,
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

impl Default for ExperienceRecordManager {
    fn default() -> Self {
        Self::new()
    }
}