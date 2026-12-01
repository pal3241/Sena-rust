//! Behavior Tree nodes.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::AgentId;
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use crate::blackboard::Blackboard;

/// Node ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub uuid::Uuid);

impl NodeId {
    pub fn new() -> Self {
        Self(uuid::Uuid::new_v4())
    }
}

impl Default for NodeId {
    fn default() -> Self {
        Self::new()
    }
}

/// Node status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeStatus {
    Success,
    Failure,
    Running,
    Cancelled,
}

/// Trait for behavior tree nodes.
pub trait BehaviorNode: Send + Sync {
    fn node_id(&self) -> NodeId;
    fn name(&self) -> &str;
    async fn tick(&self, blackboard: &mut Blackboard) -> Result<NodeStatus, CoreError>;
    fn children(&self) -> Vec<Arc<dyn BehaviorNode>>;
    fn as_any(&self) -> &dyn std::any::Any;
}

/// Base node implementation.
#[derive(Debug)]
pub struct BaseNode {
    id: NodeId,
    name: String,
}

impl BaseNode {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: NodeId::new(),
            name: name.into(),
        }
    }
}

/// Sequence node - executes children in order, fails if any fails.
pub struct Sequence {
    base: BaseNode,
    children: Vec<Arc<dyn BehaviorNode>>,
}

impl Sequence {
    pub fn new(children: Vec<Arc<dyn BehaviorNode>>) -> Self {
        Self {
            base: BaseNode::new("Sequence"),
            children,
        }
    }
}

impl BehaviorNode for Sequence {
    fn node_id(&self) -> NodeId {
        self.base.id
    }

    fn name(&self) -> &str {
        &self.base.name
    }

    async fn tick(&self, blackboard: &mut Blackboard) -> Result<NodeStatus, CoreError> {
        for child in &self.children {
            let status = child.tick(blackboard).await?;
            match status {
                NodeStatus::Success => continue,
                NodeStatus::Failure => return Ok(NodeStatus::Failure),
                NodeStatus::Running => return Ok(NodeStatus::Running),
                NodeStatus::Cancelled => return Ok(NodeStatus::Cancelled),
            }
        }
        Ok(NodeStatus::Success)
    }

    fn children(&self) -> Vec<Arc<dyn BehaviorNode>> {
        self.children.clone()
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Selector node - executes children until one succeeds.
pub struct Selector {
    base: BaseNode,
    children: Vec<Arc<dyn BehaviorNode>>,
}

impl Selector {
    pub fn new(children: Vec<Arc<dyn BehaviorNode>>) -> Self {
        Self {
            base: BaseNode::new("Selector"),
            children,
        }
    }
}

impl BehaviorNode for Selector {
    fn node_id(&self) -> NodeId {
        self.base.id
    }

    fn name(&self) -> &str {
        &self.base.name
    }

    async fn tick(&self, blackboard: &mut Blackboard) -> Result<NodeStatus, CoreError> {
        for child in &self.children {
            let status = child.tick(blackboard).await?;
            match status {
                NodeStatus::Success => return Ok(NodeStatus::Success),
                NodeStatus::Failure => continue,
                NodeStatus::Running => return Ok(NodeStatus::Running),
                NodeStatus::Cancelled => return Ok(NodeStatus::Cancelled),
            }
        }
        Ok(NodeStatus::Failure)
    }

    fn children(&self) -> Vec<Arc<dyn BehaviorNode>> {
        self.children.clone()
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Priority node - like selector but with dynamic priority.
pub struct Priority {
    base: BaseNode,
    children: Vec<(f32, Arc<dyn BehaviorNode>)>, // (priority, child)
}

impl Priority {
    pub fn new(children: Vec<Arc<dyn BehaviorNode>>) -> Self {
        Self {
            base: BaseNode::new("Priority"),
            children: children.into_iter().enumerate()
                .map(|(i, c)| (-(i as f32), c))
                .collect(),
        }
    }

    pub fn with_priorities(children: Vec<(f32, Arc<dyn BehaviorNode>)>) -> Self {
        let mut sorted = children;
        sorted.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        Self {
            base: BaseNode::new("Priority"),
            children: sorted,
        }
    }
}

impl BehaviorNode for Priority {
    fn node_id(&self) -> NodeId {
        self.base.id
    }

    fn name(&self) -> &str {
        &self.base.name
    }

    async fn tick(&self, blackboard: &mut Blackboard) -> Result<NodeStatus, CoreError> {
        for (_, child) in &self.children {
            let status = child.tick(blackboard).await?;
            match status {
                NodeStatus::Success => return Ok(NodeStatus::Success),
                NodeStatus::Failure => continue,
                NodeStatus::Running => return Ok(NodeStatus::Running),
                NodeStatus::Cancelled => return Ok(NodeStatus::Cancelled),
            }
        }
        Ok(NodeStatus::Failure)
    }

    fn children(&self) -> Vec<Arc<dyn BehaviorNode>> {
        self.children.iter().map(|(_, c)| c.clone()).collect()
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Condition node - evaluates a condition.
pub struct Condition {
    base: BaseNode,
    condition: Arc<dyn Fn(&Blackboard) -> bool + Send + Sync>,
}

impl Condition {
    pub fn new(name: impl Into<String>, condition: Arc<dyn Fn(&Blackboard) -> bool + Send + Sync>) -> Self {
        Self {
            base: BaseNode::new(name),
            condition,
        }
    }
}

impl BehaviorNode for Condition {
    fn node_id(&self) -> NodeId {
        self.base.id
    }

    fn name(&self) -> &str {
        &self.base.name
    }

    async fn tick(&self, blackboard: &mut Blackboard) -> Result<NodeStatus, CoreError> {
        if (self.condition)(blackboard) {
            Ok(NodeStatus::Success)
        } else {
            Ok(NodeStatus::Failure)
        }
    }

    fn children(&self) -> Vec<Arc<dyn BehaviorNode>> {
        vec![]
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Action node - executes an action.
pub struct Action {
    base: BaseNode,
    action: Arc<dyn Fn(&mut Blackboard) -> Result<NodeStatus, CoreError> + Send + Sync>,
}

impl Action {
    pub fn new(name: impl Into<String>, action: Arc<dyn Fn(&mut Blackboard) -> Result<NodeStatus, CoreError> + Send + Sync>) -> Self {
        Self {
            base: BaseNode::new(name),
            action,
        }
    }
}

impl BehaviorNode for Action {
    fn node_id(&self) -> NodeId {
        self.base.id
    }

    fn name(&self) -> &str {
        &self.base.name
    }

    async fn tick(&self, blackboard: &mut Blackboard) -> Result<NodeStatus, CoreError> {
        (self.action)(blackboard)
    }

    fn children(&self) -> Vec<Arc<dyn BehaviorNode>> {
        vec![]
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Decorator node - modifies child behavior.
pub struct Decorator {
    base: BaseNode,
    child: Arc<dyn BehaviorNode>,
    decorator_type: DecoratorType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecoratorType {
    Inverter,     // Invert success/failure
    Repeater(u32), // Repeat N times
    UntilSuccess, // Repeat until success
    UntilFailure, // Repeat until failure
    Timeout(std::time::Duration), // Timeout after duration
}

impl Decorator {
    pub fn new(child: Arc<dyn BehaviorNode>, decorator_type: DecoratorType) -> Self {
        Self {
            base: BaseNode::new(format!("Decorator({:?})", decorator_type)),
            child,
            decorator_type,
        }
    }
}

impl BehaviorNode for Decorator {
    fn node_id(&self) -> NodeId {
        self.base.id
    }

    fn name(&self) -> &str {
        &self.base.name
    }

    async fn tick(&self, blackboard: &mut Blackboard) -> Result<NodeStatus, CoreError> {
        match self.decorator_type {
            DecoratorType::Inverter => {
                let status = self.child.tick(blackboard).await?;
                Ok(match status {
                    NodeStatus::Success => NodeStatus::Failure,
                    NodeStatus::Failure => NodeStatus::Success,
                    s => s,
                })
            }
            DecoratorType::Repeater(count) => {
                for _ in 0..count {
                    let status = self.child.tick(blackboard).await?;
                    if status == NodeStatus::Failure {
                        return Ok(NodeStatus::Failure);
                    }
                }
                Ok(NodeStatus::Success)
            }
            DecoratorType::UntilSuccess => {
                loop {
                    let status = self.child.tick(blackboard).await?;
                    if status == NodeStatus::Success {
                        return Ok(NodeStatus::Success);
                    }
                    if status == NodeStatus::Failure {
                        return Ok(NodeStatus::Failure);
                    }
                }
            }
            DecoratorType::UntilFailure => {
                loop {
                    let status = self.child.tick(blackboard).await?;
                    if status == NodeStatus::Failure {
                        return Ok(NodeStatus::Failure);
                    }
                    if status == NodeStatus::Success {
                        return Ok(NodeStatus::Success);
                    }
                }
            }
            DecoratorType::Timeout(duration) => {
                let result = tokio::time::timeout(duration, self.child.tick(blackboard)).await;
                match result {
                    Ok(Ok(status)) => Ok(status),
                    Ok(Err(e)) => Err(e),
                    Err(_) => Ok(NodeStatus::Failure),
                }
            }
        }
    }

    fn children(&self) -> Vec<Arc<dyn BehaviorNode>> {
        vec![self.child.clone()]
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Parallel node - executes all children simultaneously.
pub struct Parallel {
    base: BaseNode,
    children: Vec<Arc<dyn BehaviorNode>>,
    success_policy: ParallelPolicy,
    failure_policy: ParallelPolicy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParallelPolicy {
    RequireAll,
    RequireOne,
    RequireCount(usize),
}

impl Parallel {
    pub fn new(children: Vec<Arc<dyn BehaviorNode>>) -> Self {
        Self {
            base: BaseNode::new("Parallel"),
            children,
            success_policy: ParallelPolicy::RequireAll,
            failure_policy: ParallelPolicy::RequireOne,
        }
    }
}

impl BehaviorNode for Parallel {
    fn node_id(&self) -> NodeId {
        self.base.id
    }

    fn name(&self) -> &str {
        &self.base.name
    }

    async fn tick(&self, blackboard: &mut Blackboard) -> Result<NodeStatus, CoreError> {
        // In real implementation, would execute children in parallel
        // For now, sequential execution
        let mut success_count = 0;
        let mut failure_count = 0;
        let mut running_count = 0;

        for child in &self.children {
            let status = child.tick(blackboard).await?;
            match status {
                NodeStatus::Success => success_count += 1,
                NodeStatus::Failure => failure_count += 1,
                NodeStatus::Running => running_count += 1,
                NodeStatus::Cancelled => {}
            }
        }

        let total = self.children.len();
        let success_required = match self.success_policy {
            ParallelPolicy::RequireAll => total,
            ParallelPolicy::RequireOne => 1,
            ParallelPolicy::RequireCount(n) => n.min(total),
        };

        let failure_required = match self.failure_policy {
            ParallelPolicy::RequireAll => total,
            ParallelPolicy::RequireOne => 1,
            ParallelPolicy::RequireCount(n) => n.min(total),
        };

        if success_count >= success_required {
            Ok(NodeStatus::Success)
        } else if failure_count >= failure_required {
            Ok(NodeStatus::Failure)
        } else if running_count > 0 {
            Ok(NodeStatus::Running)
        } else {
            Ok(NodeStatus::Failure)
        }
    }

    fn children(&self) -> Vec<Arc<dyn BehaviorNode>> {
        self.children.clone()
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}