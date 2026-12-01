//! Obstacle detection and avoidance.

use sena_core::identity::WorldPosition;
use sena_core::state::{NavigationObstacle, ObstacleType};
use sena_perception::{BlockTracker, EntityTracker};

/// Obstacle manager for detecting and avoiding obstacles.
pub struct ObstacleManager {
    config: ObstacleConfig,
}

/// Obstacle configuration.
#[derive(Debug, Clone)]
pub struct ObstacleConfig {
    pub detection_radius: f64,
    pub avoidance_radius: f64,
    pub lava_avoidance_priority: f32,
    pub void_avoidance_priority: f32,
    pub entity_avoidance_priority: f32,
    pub unpathfindable_avoidance_priority: f32,
}

impl Default for ObstacleConfig {
    fn default() -> Self {
        Self {
            detection_radius: 10.0,
            avoidance_radius: 3.0,
            lava_avoidance_priority: 1.0,
            void_avoidance_priority: 1.0,
            entity_avoidance_priority: 0.7,
            unpathfindable_avoidance_priority: 0.8,
        }
    }
}

/// Detected obstacle with avoidance info.
#[derive(Debug, Clone)]
pub struct DetectedObstacle {
    pub obstacle: NavigationObstacle,
    pub avoidance_vector: (f64, f64, f64),
    pub priority: f32,
}

impl ObstacleManager {
    pub fn new(config: ObstacleConfig) -> Self {
        Self { config }
    }

    /// Detect obstacles around a position.
    pub async fn detect_obstacles(
        &self,
        agent_id: &sena_core::identity::AgentId,
        position: WorldPosition,
        block_tracker: &BlockTracker,
        entity_tracker: &EntityTracker,
    ) -> Vec<DetectedObstacle> {
        let mut obstacles = Vec::new();

        // Check blocks
        let blocks = block_tracker.get_nearby(agent_id, position, self.config.detection_radius).await;
        for block in blocks {
            if block.is_solid && !block.is_liquid {
                let distance = position.distance_to(&block.position);
                if distance <= self.config.avoidance_radius {
                    obstacles.push(DetectedObstacle {
                        obstacle: NavigationObstacle {
                            position: block.position,
                            obstacle_type: ObstacleType::Block,
                            severity: 1.0 - (distance / self.config.avoidance_radius) as f32,
                            bypassable: false,
                        },
                        avoidance_vector: self.calculate_avoidance_vector(position, block.position),
                        priority: 1.0,
                    });
                }
            } else if block.is_liquid {
                let distance = position.distance_to(&block.position);
                if distance <= self.config.avoidance_radius {
                    let (obstacle_type, priority) = if block.block_type.contains("lava") {
                        (ObstacleType::Lava, self.config.lava_avoidance_priority)
                    } else {
                        (ObstacleType::Liquid, 0.5)
                    };

                    obstacles.push(DetectedObstacle {
                        obstacle: NavigationObstacle {
                            position: block.position,
                            obstacle_type,
                            severity: 1.0 - (distance / self.config.avoidance_radius) as f32,
                            bypassable: obstacle_type != ObstacleType::Lava,
                        },
                        avoidance_vector: self.calculate_avoidance_vector(position, block.position),
                        priority,
                    });
                }
            }
        }

        // Check entities
        let entities = entity_tracker.get_nearby(agent_id, position, self.config.detection_radius).await;
        for entity in entities {
            if entity.is_hostile {
                let distance = position.distance_to(&entity.position);
                if distance <= self.config.avoidance_radius * 2.0 {
                    obstacles.push(DetectedObstacle {
                        obstacle: NavigationObstacle {
                            position: entity.position,
                            obstacle_type: ObstacleType::Entity,
                            severity: 1.0 - (distance / (self.config.avoidance_radius * 2.0)) as f32,
                            bypassable: true,
                        },
                        avoidance_vector: self.calculate_avoidance_vector(position, entity.position),
                        priority: self.config.entity_avoidance_priority,
                    });
                }
            }
        }

        // Sort by priority and severity
        obstacles.sort_by(|a, b| {
            b.priority.partial_cmp(&a.priority).unwrap()
                .then_with(|| b.obstacle.severity.partial_cmp(&a.obstacle.severity).unwrap())
        });

        obstacles
    }

    /// Calculate avoidance vector away from obstacle.
    fn calculate_avoidance_vector(&self, from: WorldPosition, to: WorldPosition) -> (f64, f64, f64) {
        let dx = from.x - to.x;
        let dy = from.y - to.y;
        let dz = from.z - to.z;

        let length = (dx * dx + dy * dy + dz * dz).sqrt();
        if length > 0.0 {
            (dx / length, dy / length, dz / length)
        } else {
            (0.0, 0.0, 0.0)
        }
    }

    /// Combine multiple avoidance vectors.
    pub fn combine_avoidance(&self, vectors: &[(f64, f64, f64, f32)]) -> (f64, f64, f64) {
        let mut combined = (0.0, 0.0, 0.0);
        let mut total_weight = 0.0;

        for (x, y, z, weight) in vectors {
            combined.0 += x * *weight as f64;
            combined.1 += y * *weight as f64;
            combined.2 += z * *weight as f64;
            total_weight += *weight as f64;
        }

        if total_weight > 0.0 {
            (combined.0 / total_weight, combined.1 / total_weight, combined.2 / total_weight)
        } else {
            (0.0, 0.0, 0.0)
        }
    }
}