//! Retrieval compatibility checking.

use sena_core::state::KnowledgeEntry;
use sena_core::state::AgentLocalState;
use sena_core::capability::Capability;
use sena_core::event::WorldPosition;

/// Compatibility checker for knowledge retrieval.
pub struct CompatibilityChecker {
    // Checks if knowledge is compatible with current context
}

impl CompatibilityChecker {
    pub fn new() -> Self {
        Self {}
    }

    /// Check if knowledge is compatible with agent state.
    pub fn check_agent_compatibility(
        &self,
        entry: &sena_core::state::KnowledgeEntry,
        agent_state: &AgentLocalState,
    ) -> CompatibilityResult {
        let mut issues = Vec::new();
        let mut compatible = true;

        // Check health requirements
        if entry.applicable_conditions.iter().any(|c| c.contains("health_critical")) {
            if agent_state.health_ratio() > 0.3 {
                issues.push("Requires critical health but health is not critical".to_string());
                compatible = false;
            }
        }

        // Check hunger requirements
        if entry.applicable_conditions.iter().any(|c| c.contains("hunger")) {
            if agent_state.hunger_ratio() > 0.5 {
                issues.push("Requires low hunger but hunger is adequate".to_string());
                compatible = false;
            }
        }

        // Check capability requirements
        for condition in &entry.applicable_conditions {
            if condition.contains("capability:") {
                let cap_name = condition.split(':').nth(1).unwrap_or("");
                if let Ok(cap) = cap_name.parse::<sena_core::capability::Capability>() {
                    if !agent_state.capabilities.has(&cap) {
                        issues.push(format!("Missing required capability: {}", cap_name));
                        compatible = false;
                    }
                }
            }
        }

        // Check equipment requirements
        if entry.applicable_conditions.iter().any(|c| c.contains("has_armor")) {
            if agent_state.equipment.armor_durability_avg().unwrap_or(1.0) < 0.3 {
                compatible = false;
                issues.push("Requires armor but armor is damaged".to_string());
            }
        }

        CompatibilityResult {
            compatible,
            issues,
            compatibility_score: if compatible { 1.0 } else { 0.0 },
        }
    }

    /// Check if knowledge is compatible with world state.
    pub fn check_world_compatibility(
        &self,
        entry: &sena_core::state::KnowledgeEntry,
        world_state: &WorldState,
    ) -> CompatibilityResult {
        let mut issues = Vec::new();
        let mut compatible = true;

        // Check biome requirements
        for condition in &entry.applicable_conditions {
            if condition.contains("biome:") {
                let biome = condition.split(':').nth(1).unwrap_or("");
                if world_state.current_biome != biome {
                    compatible = false;
                    issues.push(format!("Requires biome '{}' but in '{}'", biome, world_state.current_biome));
                }
            }
        }

        // Check time of day
        if entry.applicable_conditions.iter().any(|c| c.contains("night")) {
            if world_state.time_of_day > 6 && world_state.time_of_day < 18 {
                compatible = false;
                issues.push("Requires night but it's daytime".to_string());
            }
        }

        // Check weather
        if entry.applicable_conditions.iter().any(|c| c.contains("rain")) {
            if !world_state.weather.contains("rain") {
                compatible = false;
                issues.push("Requires rain but weather is clear".to_string());
            }
        }

        CompatibilityResult {
            compatible,
            issues,
            compatibility_score: if compatible { 1.0 } else { 0.0 },
        }
    }

    /// Check if knowledge is compatible with task.
    pub fn check_task_compatibility(
        &self,
        entry: &sena_core::state::KnowledgeEntry,
        task: &TaskContext,
    ) -> CompatibilityResult {
        let mut issues = Vec::new();
        let mut compatible = true;

        // Check if knowledge is relevant to task
        let task_keywords: Vec<&str> = task.objective.split_whitespace().collect();
        let desc_words: Vec<&str> = entry.description.split_whitespace().collect();

        let relevance = task_keywords.iter()
            .filter(|kw| desc_words.iter().any(|dw| dw.to_lowercase().contains(&kw.to_lowercase())))
            .count();

        if relevance == 0 {
            compatible = false;
            issues.push("Knowledge not relevant to current task".to_string());
        }

        // Check if required capabilities match
        for cap in &task.required_capabilities {
            if entry.known_limitations.iter().any(|l| l.contains(&format!("{:?}", cap))) {
                compatible = false;
                issues.push(format!("Knowledge has limitation for required capability: {:?}", cap));
            }
        }

        CompatibilityResult {
            compatible,
            issues,
            compatibility_score: if compatible { 1.0 } else { 0.0 },
        }
    }
}

/// Compatibility check result.
#[derive(Debug, Clone)]
pub struct CompatibilityResult {
    pub compatible: bool,
    pub issues: Vec<String>,
    pub compatibility_score: f32,
}

/// World state for compatibility checking.
#[derive(Debug, Clone)]
pub struct WorldState {
    pub current_biome: String,
    pub time_of_day: u64,
    pub weather: String,
    pub light_level: u8,
}

/// Task context for compatibility checking.
#[derive(Debug, Clone)]
pub struct TaskContext {
    pub objective: String,
    pub required_capabilities: Vec<sena_core::capability::Capability>,
    pub task_type: String,
}

impl Default for CompatibilityChecker {
    fn default() -> Self {
        Self::new()
    }
}