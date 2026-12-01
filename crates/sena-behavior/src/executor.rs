//! Behavior Tree executor.

use std::collections::VecDeque;
use sena_core::error::CoreError;
use crate::nodes::{BehaviorNode, NodeStatus, NodeId};
use crate::blackboard::Blackboard;
use crate::tree::TreeConfig;

/// Behavior tree executor.
pub struct BehaviorExecutor {
    current_node: Option<NodeId>,
    executed_actions: Vec<String>,
    execution_stack: VecDeque<NodeId>,
}

impl BehaviorExecutor {
    pub fn new() -> Self {
        Self {
            current_node: None,
            executed_actions: Vec::new(),
            execution_stack: VecDeque::new(),
        }
    }

    /// Execute a behavior tree.
    pub async fn execute(
        &mut self,
        root: Arc<dyn BehaviorNode>,
        blackboard: &mut Blackboard,
        config: &TreeConfig,
    ) -> Result<NodeStatus, CoreError> {
        self.current_node = Some(root.node_id());
        self.execution_stack.clear();
        self.executed_actions.clear();

        let mut status = self.tick_node(root, blackboard, 0, config).await?;

        // Handle running status
        while status == NodeStatus::Running {
            // In real implementation, would wait for next tick
            // For now, just return running
            break;
        }

        self.current_node = None;
        Ok(status)
    }

    fn tick_node(
        &mut self,
        node: Arc<dyn BehaviorNode>,
        blackboard: &mut Blackboard,
        depth: usize,
        config: &TreeConfig,
    ) -> Result<NodeStatus, CoreError> {
        if depth > config.max_depth {
            return Err(CoreError::Internal("Behavior tree max depth exceeded".to_string()));
        }

        self.current_node = Some(node.node_id());
        self.execution_stack.push_back(node.node_id());

        // Check if this is an action node
        if let Some(action) = node.as_any().downcast_ref::<crate::nodes::Action>() {
            self.executed_actions.push(action.name().to_string());
        }

        let status = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(node.tick(blackboard))
        })?;

        self.execution_stack.pop_back();
        if !self.execution_stack.is_empty() {
            self.current_node = Some(*self.execution_stack.back().unwrap());
        } else {
            self.current_node = None;
        }

        Ok(status)
    }

    /// Get currently executing node.
    pub fn current_node(&self) -> Option<NodeId> {
        self.current_node
    }

    /// Get executed actions in this tick.
    pub fn executed_actions(&self) -> Vec<String> {
        self.executed_actions.clone()
    }

    /// Reset executor state.
    pub fn reset(&mut self) {
        self.current_node = None;
        self.executed_actions.clear();
        self.execution_stack.clear();
    }
}

impl Default for BehaviorExecutor {
    fn default() -> Self {
        Self::new()
    }
}