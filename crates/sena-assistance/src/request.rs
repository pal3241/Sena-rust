//! Help request management.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{HelpRequestId, AgentId, GroupId, Capability};
use sena_core::event::{HelpType, Urgency, WorldPosition};
use sena_core::error::CoreError;

/// Help request manager.
pub struct HelpRequestManager {
    requests: Arc<RwLock<HashMap<HelpRequestId, HelpRequestEntry>>>,
    agent_requests: Arc<RwLock<HashMap<AgentId, Vec<HelpRequestId>>>>,
    group_requests: Arc<RwLock<HashMap<GroupId, Vec<HelpRequestId>>>>,
    config: RequestConfig,
}

/// Request configuration.
#[derive(Debug, Clone)]
pub struct RequestConfig {
    pub max_requests_per_agent: usize,
    pub default_timeout_secs: u64,
}

impl Default for RequestConfig {
    fn default() -> Self {
        Self {
            max_requests_per_agent: 5,
            default_timeout_secs: 300,
        }
    }
}

/// Help request entry.
#[derive(Debug, Clone)]
struct HelpRequestEntry {
    request: sena_core::event::HelpRequest,
    status: HelpStatus,
    assigned_helper: Option<sena_core::identity::AgentId>,
    responses: Vec<HelpResponse>,
}

/// Help response from potential helper.
#[derive(Debug, Clone)]
struct HelpResponse {
    helper_id: sena_core::identity::AgentId,
    accepted: bool,
    timestamp: chrono::DateTime<chrono::Utc>,
}

/// Help status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpStatus {
    Created,
    Broadcast,
    Accepted,
    InProgress,
    Completed,
    Rejected,
    Expired,
    Cancelled,
    Failed,
}

impl HelpRequestManager {
    pub fn new(config: RequestConfig) -> Self {
        Self {
            requests: Arc::new(RwLock::new(HashMap::new())),
            agent_requests: Arc::new(RwLock::new(HashMap::new())),
            group_requests: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    /// Create a help request.
    pub fn create_request(
        &self,
        requester: sena_core::identity::AgentId,
        group_id: Option<GroupId>,
        help_type: HelpType,
        description: String,
        location: WorldPosition,
        urgency: Urgency,
        required_capabilities: Vec<sena_core::capability::Capability>,
        expires_at: chrono::DateTime<chrono::Utc>,
    ) -> Result<HelpRequestId, CoreError> {
        let request_id = HelpRequestId::new();
        let request = sena_core::event::HelpRequest {
            request_id,
            requester,
            group_id,
            help_type,
            description,
            location,
            urgency,
            required_capabilities,
            status: sena_core::event::HelpStatus::Created,
            created_at: chrono::Utc::now(),
            expires_at,
        };

        let entry = HelpRequestEntry {
            request: request.clone(),
            status: HelpStatus::Created,
            assigned_helper: None,
            responses: Vec::new(),
        };

        self.requests.write().insert(request_id, entry);
        self.agent_requests.write().entry(requester).or_default().push(request_id);
        if let Some(gid) = group_id {
            self.group_requests.write().entry(gid).or_default().push(request_id);
        }

        Ok(request_id)
    }

    /// Get request.
    pub fn get_request(&self, request_id: &HelpRequestId) -> Option<sena_core::event::HelpRequest> {
        self.requests.read().get(request_id).map(|e| e.request.clone())
    }

    /// Update request status.
    pub fn update_status(&self, request_id: &HelpRequestId, status: sena_core::event::HelpStatus) -> Result<(), CoreError> {
        let mut requests = self.requests.write();
        if let Some(entry) = requests.get_mut(request_id) {
            entry.request.status = status;
            entry.status = match status {
                sena_core::event::HelpStatus::Created => HelpStatus::Created,
                sena_core::event::HelpStatus::Broadcast => HelpStatus::Broadcast,
                sena_core::event::HelpStatus::Accepted => HelpStatus::Accepted,
                sena_core::event::HelpStatus::Completed => HelpStatus::Completed,
                sena_core::event::HelpStatus::Rejected => HelpStatus::Rejected,
                sena_core::event::HelpStatus::Expired => HelpStatus::Expired,
                sena_core::event::HelpStatus::Cancelled => HelpStatus::Cancelled,
                sena_core::event::HelpStatus::Failed => HelpStatus::Failed,
                sena_core::event::HelpStatus::InProgress => HelpStatus::InProgress,
            };
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "request_id".to_string(),
                reason: "Request not found".to_string(),
            })
        }
    }

    /// Assign helper to request.
    pub fn assign_helper(&self, request_id: &HelpRequestId, helper_id: sena_core::identity::AgentId) -> Result<(), CoreError> {
        let mut requests = self.requests.write();
        if let Some(entry) = requests.get_mut(request_id) {
            entry.assigned_helper = Some(helper_id);
            entry.status = HelpStatus::Accepted;
            entry.request.status = sena_core::event::HelpStatus::Accepted;
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "request_id".to_string(),
                reason: "Request not found".to_string(),
            })
        }
    }

    /// Add response from helper.
    pub fn add_response(&self, request_id: &HelpRequestId, helper_id: sena_core::identity::AgentId, accepted: bool) -> Result<(), CoreError> {
        let mut requests = self.requests.write();
        if let Some(entry) = requests.get_mut(request_id) {
            entry.responses.push(HelpResponse {
                helper_id,
                accepted,
                timestamp: chrono::Utc::now(),
            });
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "request_id".to_string(),
                reason: "Request not found".to_string(),
            })
        }
    }

    /// Get requests for agent.
    pub fn get_agent_requests(&self, agent_id: &sena_core::identity::AgentId) -> Vec<sena_core::event::HelpRequest> {
        self.agent_requests.read()
            .get(agent_id)
            .map(|ids| ids.iter().filter_map(|id| self.requests.read().get(id).map(|e| e.request.clone())).collect())
            .unwrap_or_default()
    }

    /// Get requests for group.
    pub fn get_group_requests(&self, group_id: &sena_core::identity::GroupId) -> Vec<sena_core::event::HelpRequest> {
        self.group_requests.read()
            .get(group_id)
            .map(|ids| ids.iter().filter_map(|id| self.requests.read().get(id).map(|e| e.request.clone())).collect())
            .unwrap_or_default()
    }

    /// Get pending requests.
    pub fn get_pending_requests(&self) -> Vec<sena_core::event::HelpRequest> {
        self.requests.read().values()
            .filter(|e| matches!(e.status, HelpStatus::Created | HelpStatus::Broadcast))
            .map(|e| e.request.clone())
            .collect()
    }

    /// Expire old requests.
    pub fn expire_old(&self) -> Vec<HelpRequestId> {
        let now = chrono::Utc::now();
        let mut expired = Vec::new();
        let mut requests = self.requests.write();

        let expired_ids: Vec<_> = requests.iter()
            .filter(|(_, e)| e.request.expires_at < now && matches!(e.status, HelpStatus::Created | HelpStatus::Broadcast))
            .map(|(id, _)| *id)
            .collect();

        for id in &expired_ids {
            if let Some(entry) = requests.get_mut(id) {
                entry.request.status = sena_core::event::HelpStatus::Expired;
                entry.status = HelpStatus::Expired;
            }
        }

        expired_ids.into_iter().cloned().collect()
    }
}

impl Default for HelpRequestManager {
    fn default() -> Self {
        Self::new(RequestConfig::default())
    }
}

use std::collections::HashMap;