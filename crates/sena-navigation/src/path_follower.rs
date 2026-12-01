//! Path follower for executing navigation paths.

use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, WorldPosition};
use sena_core::state::{Path, NavigationState, NavigationMode};
use sena_core::error::CoreError;
use sena_client::adapter::MinecraftClientAdapter;
use crate::movement::{MovementController, MovementCommand, MovementMode, MovementResult};

/// Path follower for executing navigation paths.
pub struct PathFollower {
    movement: MovementController,
    config: PathFollowerConfig,
    active_follows: Arc<RwLock<HashMap<AgentId, ActiveFollow>>>,
}

/// Path follower configuration.
#[derive(Debug, Clone)]
pub struct PathFollowerConfig {
    pub waypoint_threshold: f64,
    pub stuck_threshold: std::time::Duration,
    pub max_stuck_count: u32,
    pub replan_on_stuck: bool,
    pub look_ahead_distance: f64,
}

impl Default for PathFollowerConfig {
    fn default() -> Self {
        Self {
            waypoint_threshold: 1.5,
            stuck_threshold: std::time::Duration::from_secs(10),
            max_stuck_count: 3,
            replan_on_stuck: true,
            look_ahead_distance: 3.0,
        }
    }
}

/// Active path follow.
#[derive(Debug, Clone)]
pub struct ActiveFollow {
    pub path: Path,
    pub target: WorldPosition,
    pub mode: NavigationMode,
    pub current_waypoint_index: usize,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub last_progress_at: chrono::DateTime<chrono::Utc>,
    pub stuck_count: u32,
    pub last_position: WorldPosition,
}

impl PathFollower {
    pub fn new(movement: MovementController, config: PathFollowerConfig) -> Self {
        Self {
            movement,
            config,
            active_follows: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Start following a path.
    pub async fn follow_path(
        &self,
        agent_id: AgentId,
        path: Path,
        target: WorldPosition,
        mode: NavigationMode,
    ) -> Result<(), CoreError> {
        let follow = ActiveFollow {
            path,
            target,
            mode,
            current_waypoint_index: 0,
            started_at: chrono::Utc::now(),
            last_progress_at: chrono::Utc::now(),
            stuck_count: 0,
            last_position: WorldPosition::default(),
        };

        self.active_follows.write().insert(agent_id, follow);
        Ok(())
    }

    /// Update path following.
    pub async fn update(
        &self,
        client: &MinecraftClientAdapter,
        agent_id: AgentId,
        current_position: WorldPosition,
    ) -> Result<PathFollowResult, CoreError> {
        let mut follows = self.active_follows.write();
        let follow = follows.get_mut(&agent_id).ok_or_else(|| {
            CoreError::NavigationFailed { reason: "No active path follow".to_string() }
        })?;

        // Check if reached current waypoint
        if follow.current_waypoint_index < follow.path.waypoints.len() {
            let current_waypoint = follow.path.waypoints[follow.current_waypoint_index];
            let distance = current_position.distance_to(&current_waypoint);

            if distance <= self.config.waypoint_threshold {
                // Reached waypoint, move to next
                follow.current_waypoint_index += 1;
                follow.last_progress_at = chrono::Utc::now();
                follow.last_position = current_position;
            }
        }

        // Check if path is complete
        if follow.current_waypoint_index >= follow.path.waypoints.len() {
            let final_distance = current_position.distance_to(&follow.target);
            if final_distance <= self.config.waypoint_threshold {
                self.active_follows.remove(&agent_id);
                return Ok(PathFollowResult::Completed);
            }
        }

        // Check for stuck
        let distance_moved = current_position.distance_to(&follow.last_position);
        if distance_moved < 0.5 {
            let time_since_progress = chrono::Utc::now() - follow.last_progress_at;
            if time_since_progress > chrono::Duration::from_std(self.config.stuck_threshold).unwrap() {
                follow.stuck_count += 1;
                follow.last_progress_at = chrono::Utc::now();

                if follow.stuck_count >= self.config.max_stuck_count {
                    self.active_follows.remove(&agent_id);
                    return Ok(PathFollowResult::Stuck);
                }

                if self.config.replan_on_stuck {
                    return Ok(PathFollowResult::NeedsReplan);
                }
            }
        } else {
            follow.last_position = current_position;
        }

        // Move toward next waypoint
        if follow.current_waypoint_index < follow.path.waypoints.len() {
            let target = follow.path.waypoints[follow.current_waypoint_index];
            let movement_mode = match follow.mode {
                NavigationMode::Walk => MovementMode::Walk,
                NavigationMode::Sprint => MovementMode::Sprint,
                NavigationMode::Swim => MovementMode::Swim,
                NavigationMode::Fly => MovementMode::Fly,
                NavigationMode::Climb => MovementMode::Walk,
                NavigationMode::Pathfind => MovementMode::Walk,
                NavigationMode::None => MovementMode::Walk,
            };

            let result = self.movement.execute(client, agent_id, MovementCommand::MoveTo {
                target,
                mode: movement_mode,
            }).await?;

            if !result.success {
                return Ok(PathFollowResult::Failed(result.message));
            }
        }

        Ok(PathFollowResult::InProgress)
    }

    /// Stop following path.
    pub async fn stop(&self, agent_id: &AgentId) {
        self.active_follows.write().remove(agent_id);
    }

    /// Get current follow state.
    pub fn get_follow(&self, agent_id: &AgentId) -> Option<ActiveFollow> {
        self.active_follows.read().get(agent_id).cloned()
    }

    /// Check if following a path.
    pub fn is_following(&self, agent_id: &AgentId) -> bool {
        self.active_follows.read().contains_key(agent_id)
    }
}

/// Path follow result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathFollowResult {
    InProgress,
    Completed,
    Stuck,
    NeedsReplan,
    Failed(String),
}

use std::collections::HashMap;