//! Scoring system for utility AI.

use sena_core::identity::{AgentId, TaskId};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;

/// Scoring context.
#[derive(Debug, Clone)]
pub struct ScoringContext<'a> {
    pub agent_state: &'a AgentLocalState,
    pub task_id: Option<TaskId>,
    pub world_state: Option<&'a WorldState>,
}

/// World state for scoring.
#[derive(Debug, Clone, Default)]
pub struct WorldState {
    pub nearby_entities: Vec<EntityInfo>,
    pub nearby_blocks: Vec<BlockInfo>,
    pub time_of_day: u64,
    pub weather: String,
    pub light_level: u8,
}

/// Entity info.
#[derive(Debug, Clone)]
pub struct EntityInfo {
    pub entity_id: u32,
    pub entity_type: String,
    pub position: sena_core::event::WorldPosition,
    pub is_hostile: bool,
    pub distance: f64,
}

/// Block info.
#[derive(Debug, Clone)]
pub struct BlockInfo {
    pub position: sena_core::event::WorldPosition,
    pub block_type: String,
    pub is_solid: bool,
    pub distance: f64,
}

/// Scorer trait.
pub trait Scorer: Send + Sync {
    fn name(&self) -> &str;
    async fn score(&self, context: &ScoringContext) -> Result<f32, CoreError>;
}

/// Utility scorer with weight.
pub struct UtilityScorer {
    pub name: String,
    pub weight: f32,
    pub scorer: Box<dyn Scorer>,
}

impl UtilityScorer {
    pub fn new(name: impl Into<String>, weight: f32, scorer: Box<dyn Scorer>) -> Self {
        Self {
            name: name.into(),
            weight,
            scorer,
        }
    }

    pub async fn score(&self, context: &ScoringContext) -> Result<f32, CoreError> {
        let base_score = self.scorer.score(context).await?;
        Ok(base_score * self.weight)
    }
}

/// Composite scorer combining multiple scorers.
pub struct CompositeScorer {
    scorers: Vec<UtilityScorer>,
    aggregation: AggregationMethod,
}

/// Aggregation method for composite scorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregationMethod {
    Sum,
    Average,
    WeightedSum,
    Max,
    Min,
}

impl CompositeScorer {
    pub fn new(scorers: Vec<UtilityScorer>, aggregation: AggregationMethod) -> Self {
        Self { scorers, aggregation }
    }

    pub async fn score(&self, context: &ScoringContext) -> Result<f32, CoreError> {
        let scores: Vec<f32> = futures::future::join_all(
            self.scorers.iter().map(|s| s.score(context))
        ).await.into_iter().collect::<Result<Vec<_>, _>>()?;

        Ok(match self.aggregation {
            AggregationMethod::Sum => scores.iter().sum(),
            AggregationMethod::Average => scores.iter().sum::<f32>() / scores.len().max(1) as f32,
            AggregationMethod::WeightedSum => scores.iter().sum(), // Weights already applied
            AggregationMethod::Max => scores.into_iter().fold(0.0, f32::max),
            AggregationMethod::Min => scores.into_iter().fold(f32::MAX, f32::min),
        })
    }
}