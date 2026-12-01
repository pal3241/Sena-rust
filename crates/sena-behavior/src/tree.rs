//! Behavior Tree structure.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::AgentId;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use crate::nodes::{BehaviorNode, NodeStatus, NodeId};
use crate::blackboard::Blackboard;
use crate::executor::BehaviorExecutor;

/// Behavior Tree for complex agent behaviors.
pub struct BehaviorTree {
    root: Option<Arc<dyn BehaviorNode>>,
    blackboard: Arc<Blackboard>,
    executor: BehaviorExecutor,
    configs: HashMap<AgentId, TreeConfig>,
}

/// Tree configuration per agent.
#[derive(Debug, Clone)]
pub struct TreeConfig {
    pub max_depth: usize,
    pub tick_interval_ms: u64,
    pub enable_parallel: bool,
}

impl Default for TreeConfig {
    fn default() -> Self {
        Self {
            max_depth: 100,
            tick_interval_ms: 100,
            enable_parallel: false,
        }
    }
}

impl BehaviorTree {
    pub fn new() -> Self {
        Self {
            root: None,
            blackboard: Arc::new(Blackboard::new()),
            executor: BehaviorExecutor::new(),
            configs: HashMap::new(),
        }
    }

    pub fn with_root(mut self, root: Arc<dyn BehaviorNode>) -> Self {
        self.root = Some(root);
        self
    }

    pub fn with_blackboard(mut self, blackboard: Arc<Blackboard>) -> Self {
        self.blackboard = blackboard;
        self
    }

    /// Set root node.
    pub fn set_root(&mut self, root: Arc<dyn BehaviorNode>) {
        self.root = Some(root);
    }

    /// Get blackboard.
    pub fn blackboard(&self) -> Arc<Blackboard> {
        self.blackboard.clone()
    }

    /// Execute behavior tree for agent.
    pub async fn execute(&self, agent_id: AgentId, agent_state: &AgentLocalState) -> Result<BehaviorResult, CoreError> {
        let root = self.root.as_ref().ok_or_else(|| CoreError::NotImplemented { feature: "Behavior tree root not set".to_string() })?;

        let config = self.configs.get(&agent_id).cloned().unwrap_or_default();
        let mut blackboard = self.blackboard.clone();
        
        // Update blackboard with agent state
        blackboard.set("agent_state", agent_state.clone());
        blackboard.set("agent_id", agent_id);

        // Execute tree
        let status = self.executor.execute(root.clone(), &mut blackboard, &config).await?;

        Ok(BehaviorResult {
            status,
            active_node: self.executor.current_node(),
            actions: self.executor.executed_actions(),
        })
    }

    /// Set configuration for agent.
    pub fn set_config(&mut self, agent_id: AgentId, config: TreeConfig) {
        self.configs.insert(agent_id, config);
    }

    /// Build a mining behavior tree.
    pub fn build_mining_tree() -> Arc<dyn BehaviorNode> {
        use crate::nodes::{Sequence, Condition, Action, Selector};

        Arc::new(Sequence::new(vec![
            Arc::new(Condition::new("has_pickaxe", |bb| {
                bb.get::<bool>("has_pickaxe").unwrap_or(false)
            })),
            Arc::new(Condition::new("inventory_not_full", |bb| {
                bb.get::<bool>("inventory_not_full").unwrap_or(true)
            })),
            Arc::new(Selector::new(vec![
                Arc::new(Sequence::new(vec![
                    Arc::new(Condition::new("target_ore_found", |bb| {
                        bb.get::<bool>("target_ore_found").unwrap_or(false)
                    })),
                    Arc::new(Action::new("mine_ore", |bb| {
                        // Mine the ore
                        NodeStatus::Success
                    })),
                ])),
                Arc::new(Sequence::new(vec![
                    Arc::new(Action::new("find_ore", |bb| {
                        // Find ore
                        NodeStatus::Success
                    })),
                    Arc::new(Action::new("move_to_ore", |bb| {
                        // Move to ore
                        NodeStatus::Running
                    })),
                ])),
            ])),
            Arc::new(Action::new("collect_drops", |bb| {
                NodeStatus::Success
            })),
        ]))
    }

    /// Build a survival behavior tree.
    pub fn build_survival_tree() -> Arc<dyn BehaviorNode> {
        use crate::nodes::{Sequence, Condition, Action, Selector, Priority};

        Arc::new(Priority::new(vec![
            // Emergency health
            Arc::new(Sequence::new(vec![
                Arc::new(Condition::new("health_critical", |bb| {
                    bb.get::<f32>("health_ratio").unwrap_or(1.0) < 0.3
                })),
                Arc::new(Action::new("emergency_heal", |bb| {
                    NodeStatus::Success
                })),
            ])),
            // Emergency hunger
            Arc::new(Sequence::new(vec![
                Arc::new(Condition::new("hunger_critical", |bb| {
                    bb.get::<f32>("hunger_ratio").unwrap_or(1.0) < 0.3
                })),
                Arc::new(Action::new("emergency_eat", |bb| {
                    NodeStatus::Success
                })),
            ])),
            // Threat response
            Arc::new(Sequence::new(vec![
                Arc::new(Condition::new("threat_critical", |bb| {
                    bb.get::<u8>("threat_level").unwrap_or(0) >= 4
                })),
                Arc::new(Action::new("emergency_retreat", |bb| {
                    NodeStatus::Success
                })),
            ])),
            // Normal survival
            Arc::new(Selector::new(vec![
                Arc::new(Sequence::new(vec![
                    Arc::new(Condition::new("hungry", |bb| {
                        bb.get::<f32>("hunger_ratio").unwrap_or(1.0) < 0.6
                    })),
                    Arc::new(Action::new("eat_food", |bb| {
                        NodeStatus::Success
                    })),
                ])),
                Arc::new(Sequence::new(vec![
                    Arc::new(Condition::new("injured", |bb| {
                        bb.get::<f32>("health_ratio").unwrap_or(1.0) < 0.7
                    })),
                    Arc::new(Action::new("heal", |bb| {
                        NodeStatus::Success
                    })),
                ])),
            ])),
        ]))
    }
}

impl Default for BehaviorTree {
    fn default() -> Self {
        Self::new()
    }
}

/// Behavior execution result.
#[derive(Debug, Clone)]
pub struct BehaviorResult {
    pub status: BehaviorStatus,
    pub active_node: Option<NodeId>,
    pub actions: Vec<String>,
}

/// Behavior status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BehaviorStatus {
    Success,
    Failure,
    Running,
    Cancelled,
}