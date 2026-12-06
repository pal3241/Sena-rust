//! Action scheduler: accepts requests, validates via safety gate, queues for execution.

use std::collections::VecDeque;
use std::sync::Arc;

use dashmap::DashMap;
use parking_lot::Mutex;
use sena_core::{
    ActionId, ActionPlan, ActionRequest, ActionResult, ActionStatus, ClientError,
    MinecraftClientAdapter, SafetyContext, SafetyDecision,
};
use sena_safety::SafetyGate;

/// An action waiting to be executed.
#[derive(Debug)]
struct QueuedAction {
    request: ActionRequest,
    plan: ActionPlan,
    status: ActionStatus,
}

impl QueuedAction {
    fn new(request: ActionRequest, plan: ActionPlan) -> Self {
        Self {
            request,
            plan,
            status: ActionStatus::Ready,
        }
    }
}

/// Schedules and manages action execution order.
pub struct ActionScheduler {
    client: Arc<dyn MinecraftClientAdapter>,
    gate: Arc<SafetyGate>,
    queue: Arc<DashMap<ActionId, QueuedAction>>,
    pending_order: Arc<Mutex<VecDeque<ActionId>>>,
}

impl ActionScheduler {
    pub fn new(client: Arc<dyn MinecraftClientAdapter>, gate: Arc<SafetyGate>) -> Self {
        Self {
            client,
            gate,
            queue: Arc::new(DashMap::new()),
            pending_order: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    /// Submit an action request and plan for execution.
    ///
    /// The action is validated by the safety gate before being queued.
    pub fn submit(
        &self,
        request: ActionRequest,
        plan: ActionPlan,
    ) -> Result<ActionId, ClientError> {
        let action_id = request.action_id;
        let context = SafetyContext::default();
        let decision = self.gate.evaluate(&request, &plan, &context);

        match decision {
            SafetyDecision::Allow => {}
            SafetyDecision::Reject { reason } => {
                return Err(ClientError::Internal(format!(
                    "policy rejected action: {}",
                    reason
                )));
            }
            SafetyDecision::RequireApproval { reason } => {
                return Err(ClientError::Internal(format!(
                    "action requires approval: {}",
                    reason
                )));
            }
            SafetyDecision::Defer { reason } => {
                return Err(ClientError::Internal(format!(
                    "action deferred: {}",
                    reason
                )));
            }
        }

        let queued = QueuedAction::new(request, plan);
        self.queue.insert(action_id, queued);
        self.pending_order.lock().push_back(action_id);
        Ok(action_id)
    }

    /// Cancel a pending action by its ID.
    pub fn cancel(&self, action_id: ActionId) -> Result<(), ClientError> {
        self.queue.remove(&action_id);
        let mut order = self.pending_order.lock();
        if let Some(pos) = order.iter().position(|id| *id == action_id) {
            order.remove(pos);
        }
        Ok(())
    }

    /// Get the list of pending action IDs in submission order.
    pub fn pending_actions(&self) -> Vec<ActionId> {
        self.pending_order.lock().iter().cloned().collect()
    }

    /// Get a queued action by ID.
    pub fn get_action(&self, action_id: ActionId) -> Option<(ActionRequest, ActionPlan)> {
        self.queue
            .get(&action_id)
            .map(|entry| (entry.request.clone(), entry.plan.clone()))
    }

    /// Mark an action as running.
    pub fn mark_running(&self, action_id: ActionId) {
        if let Some(mut entry) = self.queue.get_mut(&action_id) {
            entry.status = ActionStatus::Running;
        }
    }

    /// Mark an action as completed with a result.
    pub fn mark_completed(&self, action_id: ActionId, result: ActionResult) {
        if let Some(mut entry) = self.queue.get_mut(&action_id) {
            entry.status = result.status;
        }
        // Remove from pending order
        let mut order = self.pending_order.lock();
        if let Some(pos) = order.iter().position(|id| *id == action_id) {
            order.remove(pos);
        }
    }
}
