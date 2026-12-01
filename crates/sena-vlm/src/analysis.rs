//! Visual analysis types and configuration.

use serde::{Deserialize, Serialize};

/// Visual observation from VLM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualObservation {
    pub observation: String,
    pub confidence: f32,
    pub evidence: String,
    pub mobs: Vec<DetectedMob>,
    pub blocks: Vec<DetectedBlock>,
    pub players: Vec<DetectedPlayer>,
    pub hazards: Vec<DetectedHazard>,
    pub structures: Vec<DetectedStructure>,
}

/// Detected mob.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedMob {
    pub mob_type: String,
    pub position: Option<String>,
    pub distance_estimate: String,
    pub behavior: String,
    pub threat_level: ThreatLevel,
}

/// Detected block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedBlock {
    pub block_type: String,
    pub position: Option<String>,
    pub significance: String,
    pub is_hazard: bool,
}

/// Detected player.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedPlayer {
    pub username: Option<String>,
    pub position: Option<String>,
    pub activity: String,
    pub distance_estimate: String,
}

/// Detected hazard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedHazard {
    pub hazard_type: String,
    pub position: Option<String>,
    pub severity: HazardSeverity,
    pub description: String,
}

/// Detected structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedStructure {
    pub structure_type: String,
    pub position: Option<String>,
    pub description: String,
}

/// Threat level from visual analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThreatLevel {
    None,
    Low,
    Moderate,
    High,
    Critical,
}

/// Hazard severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HazardSeverity {
    Minor,
    Moderate,
    Severe,
    Deadly,
}

/// Visual analysis configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualAnalysisConfig {
    pub detect_mobs: bool,
    pub detect_blocks: bool,
    pub detect_players: bool,
    pub detect_hazards: bool,
    pub detect_structures: bool,
}

impl Default for VisualAnalysisConfig {
    fn default() -> Self {
        Self {
            detect_mobs: true,
            detect_blocks: true,
            detect_players: true,
            detect_hazards: true,
            detect_structures: true,
        }
    }
}

/// Visual processing pipeline configuration.
#[derive(Debug, Clone)]
pub struct VisualPipelineConfig {
    pub screenshot_interval_ms: u64,
    pub analysis_interval_ms: u64,
    pub max_concurrent_analyses: usize,
    pub confidence_threshold: f32,
}

impl Default for VisualPipelineConfig {
    fn default() -> Self {
        Self {
            screenshot_interval_ms: 5000,
            analysis_interval_ms: 10000,
            max_concurrent_analyses: 2,
            confidence_threshold: 0.7,
        }
    }
}