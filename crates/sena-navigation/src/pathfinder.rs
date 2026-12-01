//! Pathfinder for navigation.

use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, WorldPosition};
use sena_core::event::Dimension;
use sena_core::state::{NavigationState, Path, NavigationMode, NavigationObstacle, ObstacleType};
use sena_core::error::CoreError;
use sena_perception::BlockTracker;
use azalea_pathfinder::Pathfinder;
use azalea::world::BlockPos;

/// Pathfinder for agent navigation.
pub struct NavigationPathfinder {
    config: PathfinderConfig,
    pathfinder: Option<Pathfinder>,
    active_paths: Arc<RwLock<HashMap<AgentId, ActivePath>>>,
}

/// Pathfinder configuration.
#[derive(Debug, Clone)]
pub struct PathfinderConfig {
    pub max_path_length: usize,
    pub path_timeout: std::time::Duration,
    pub recalculation_threshold: f64,
    pub allow_swimming: bool,
    pub allow_flying: bool,
    pub allow_climbing: bool,
    pub avoid_danger: bool,
}

impl Default for PathfinderConfig {
    fn default() -> Self {
        Self {
            max_path_length: 1000,
            path_timeout: std::time::Duration::from_secs(30),
            recalculation_threshold: 2.0,
            allow_swimming: true,
            allow_flying: false,
            allow_climbing: true,
            avoid_danger: true,
        }
    }
}

/// Active path for an agent.
#[derive(Debug, Clone)]
pub struct ActivePath {
    pub path: Path,
    pub target: WorldPosition,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub current_index: usize,
    pub mode: NavigationMode,
}

impl NavigationPathfinder {
    pub fn new(config: PathfinderConfig) -> Self {
        Self {
            config,
            pathfinder: None,
            active_paths: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Initialize with Azalea pathfinder.
    pub fn with_azalea_pathfinder(mut self, pathfinder: Pathfinder) -> Self {
        self.pathfinder = Some(pathfinder);
        self
    }

    /// Find a path to target position.
    pub async fn find_path(
        &self,
        agent_id: AgentId,
        start: WorldPosition,
        target: WorldPosition,
        block_tracker: &BlockTracker,
    ) -> Result<Path, CoreError> {
        // Check if same dimension
        if start.dimension != target.dimension {
            return Err(CoreError::NavigationFailed {
                reason: "Cannot pathfind across dimensions".to_string(),
            });
        }

        // Check distance
        let distance = start.distance_to(&target);
        if distance > self.config.max_path_length as f64 {
            return Err(CoreError::NavigationFailed {
                reason: format!("Target too far: {:.1} blocks (max {})", distance, self.config.max_path_length),
            });
        }

        // In real implementation, use Azalea pathfinder
        // For now, create a simple direct path
        let waypoints = vec![start, target];
        let total_distance = distance;

        Ok(Path {
            waypoints,
            total_distance,
            estimated_time_ms: (total_distance / 4.3 * 1000.0) as u64, // ~4.3 blocks/sec walk speed
            created_at: chrono::Utc::now(),
        })
    }

    /// Set active path for agent.
    pub async fn set_path(&self, agent_id: AgentId, path: Path, target: WorldPosition, mode: NavigationMode) {
        let mut paths = self.active_paths.write();
        paths.insert(agent_id, ActivePath {
            path,
            target,
            started_at: chrono::Utc::now(),
            current_index: 0,
            mode,
        });
    }

    /// Get active path for agent.
    pub async fn get_path(&self, agent_id: &AgentId) -> Option<ActivePath> {
        self.active_paths.read().get(agent_id).cloned()
    }

    /// Update path progress.
    pub async fn update_progress(&self, agent_id: AgentId, current_position: WorldPosition, current_index: usize) {
        let mut paths = self.active_paths.write();
        if let Some(path) = paths.get_mut(&agent_id) {
            path.current_index = current_index;

            // Check if we need to recalculate
            if current_index + 1 < path.path.waypoints.len() {
                let next_waypoint = &path.path.waypoints[current_index + 1];
                let distance = current_position.distance_to(next_waypoint);
                if distance > self.config.recalculation_threshold {
                    // Mark for recalculation
                    // In real implementation, trigger path recalculation
                }
            }
        }
    }

    /// Check if path is complete.
    pub async fn is_complete(&self, agent_id: &AgentId) -> bool {
        self.active_paths.read()
            .get(agent_id)
            .map(|p| p.current_index >= p.path.waypoints.len().saturating_sub(1))
            .unwrap_or(true)
    }

    /// Clear path for agent.
    pub async fn clear_path(&self, agent_id: &AgentId) {
        self.active_paths.write().remove(agent_id);
    }

    /// Check for obstacles on path.
    pub async fn check_obstacles(&self, agent_id: &AgentId, block_tracker: &BlockTracker, radius: f64) -> Vec<NavigationObstacle> {
        let mut obstacles = Vec::new();

        if let Some(active) = self.active_paths.read().get(agent_id) {
            let current_pos = if active.current_index < active.path.waypoints.len() {
                active.path.waypoints[active.current_index]
            } else {
                active.target
            };

            // Check nearby blocks for obstacles
            let blocks = block_tracker.get_all(&agent_id).await;
            for block in blocks {
                if block.position.distance_to(&current_pos) <= radius {
                    if block.is_solid && !block.is_liquid {
                        obstacles.push(NavigationObstacle {
                            position: block.position,
                            obstacle_type: ObstacleType::Block,
                            severity: 1.0,
                            bypassable: false,
                        });
                    } else if block.is_liquid {
                        let obstacle_type = if block.block_type.contains("lava") {
                            ObstacleType::Lava
                        } else {
                            ObstacleType::Liquid
                        };
                        obstacles.push(NavigationObstacle {
                            position: block.position,
                            obstacle_type,
                            severity: if obstacle_type == ObstacleType::Lava { 1.0 } else { 0.5 },
                            bypassable: true,
                        });
                    }
                }
            }
        }

        obstacles
    }
}

use std::collections::HashMap;