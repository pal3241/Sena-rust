//! Resource transfer between agents.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, GroupId, TransferId, TaskId};
use sena_core::event::ItemIdentifier;
use sena_core::error::CoreError;

/// Resource transfer manager.
pub struct TransferManager {
    transfers: Arc<RwLock<HashMap<TransferId, Transfer>>>,
    agent_transfers: Arc<RwLock<HashMap<AgentId, Vec<TransferId>>>>,
    config: TransferConfig,
}

/// Transfer configuration.
#[derive(Debug, Clone)]
pub struct TransferConfig {
    pub default_timeout_secs: u64,
    pub max_transfers_per_agent: usize,
}

impl Default for TransferConfig {
    fn default() -> Self {
        Self {
            default_timeout_secs: 300,
            max_transfers_per_agent: 5,
        }
    }
}

/// Transfer status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransferStatus {
    Requested,
    Reserved,
    Accepted,
    InTransit,
    Delivered,
    Failed,
    Cancelled,
}

/// Transfer record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transfer {
    pub transfer_id: TransferId,
    pub from_agent: Option<AgentId>,
    pub to_agent: AgentId,
    pub group_id: Option<GroupId>,
    pub task_id: Option<TaskId>,
    pub item: ItemIdentifier,
    pub amount: u32,
    pub status: TransferStatus,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub accepted_at: Option<chrono::DateTime<chrono::Utc>>,
    pub in_transit_at: Option<chrono::DateTime<chrono::Utc>>,
    pub delivered_at: Option<chrono::DateTime<chrono::Utc>>,
    pub priority: sena_core::identity::Priority,
}

impl TransferManager {
    pub fn new(config: TransferConfig) -> Self {
        Self {
            transfers: Arc::new(RwLock::new(HashMap::new())),
            agent_transfers: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    /// Initiate a transfer.
    pub fn initiate_transfer(
        &self,
        from_agent: Option<AgentId>,
        to_agent: AgentId,
        group_id: Option<GroupId>,
        task_id: Option<TaskId>,
        item: ItemIdentifier,
        amount: u32,
        priority: sena_core::identity::Priority,
    ) -> Result<TransferId, CoreError> {
        let transfer_id = TransferId::new();
        let now = chrono::Utc::now();

        let transfer = Transfer {
            transfer_id,
            from_agent,
            to_agent,
            group_id,
            task_id: None,
            item,
            amount,
            status: TransferStatus::Requested,
            created_at: now,
            accepted_at: None,
            in_transit_at: None,
            delivered_at: None,
            priority,
        };

        self.transfers.write().insert(transfer_id, transfer.clone());
        self.agent_transfers.write().entry(to_agent).or_default().push(transfer_id);

        Ok(transfer_id)
    }

    /// Accept transfer.
    pub fn accept(&self, transfer_id: &TransferId, from_agent: AgentId) -> Result<(), CoreError> {
        let mut transfers = self.transfers.write();
        let transfer = transfers.get_mut(transfer_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "transfer_id".to_string(),
                reason: "Transfer not found".to_string(),
            })?;

        if transfer.from_agent != Some(from_agent) {
            return Err(CoreError::InvalidInput {
                field: "from_agent".to_string(),
                reason: "Transfer not from this agent".to_string(),
            });
        }

        transfer.from_agent = Some(from_agent);
        transfer.status = TransferStatus::Accepted;
        transfer.accepted_at = Some(chrono::Utc::now());

        // Also add to from_agent's transfers
        self.agent_transfers.write().entry(from_agent).or_default().push(*transfer_id);

        Ok(())
    }

    /// Start transit.
    pub fn start_transit(&self, transfer_id: &TransferId) -> Result<(), CoreError> {
        let mut transfers = self.transfers.write();
        let transfer = transfers.get_mut(transfer_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "transfer_id".to_string(),
                reason: "Transfer not found".to_string(),
            })?;

        if transfer.status != TransferStatus::Accepted {
            return Err(CoreError::InvalidInput {
                field: "status".to_string(),
                reason: "Transfer must be accepted first".to_string(),
            });
        }

        transfer.status = TransferStatus::InTransit;
        transfer.in_transit_at = Some(chrono::Utc::now());
        Ok(())
    }

    /// Complete delivery.
    pub fn deliver(&self, transfer_id: &TransferId) -> Result<(), CoreError> {
        let mut transfers = self.transfers.write();
        let transfer = transfers.get_mut(transfer_id)
            .ok_or_else(|| CoreError::InvalidInput {
                field: "transfer_id".to_string(),
                reason: "Transfer not found".to_string(),
            })?;

        transfer.status = TransferStatus::Delivered;
        transfer.delivered_at = Some(chrono::Utc::now());
        Ok(())
    }

    /// Cancel transfer.
    pub fn cancel(&self, transfer_id: &TransferId) -> Result<(), CoreError> {
        let mut transfers = self.transfers.write();
        if let Some(transfer) = transfers.get_mut(transfer_id) {
            transfer.status = TransferStatus::Cancelled;
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "transfer_id".to_string(),
                reason: "Transfer not found".to_string(),
            })
        }
    }

    /// Fail transfer.
    pub fn fail(&self, transfer_id: &TransferId, reason: String) -> Result<(), CoreError> {
        let mut transfers = self.transfers.write();
        if let Some(transfer) = transfers.get_mut(transfer_id) {
            transfer.status = TransferStatus::Failed;
            // Could store reason
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "transfer_id".to_string(),
                reason: "Transfer not found".to_string(),
            })
        }
    }

    /// Get transfer.
    pub fn get(&self, transfer_id: &TransferId) -> Option<Transfer> {
        self.transfers.read().get(transfer_id).cloned()
    }

    /// Get agent transfers.
    pub fn get_agent_transfers(&self, agent_id: &AgentId) -> Vec<Transfer> {
        self.agent_transfers.read()
            .get(agent_id)
            .map(|ids| ids.iter().filter_map(|id| self.transfers.read().get(id).cloned()).collect())
            .unwrap_or_default()
    }

    /// Get pending transfers for agent.
    pub fn get_pending_for_agent(&self, agent_id: &AgentId) -> Vec<Transfer> {
        self.agent_transfers.read()
            .get(agent_id)
            .map(|ids| ids.iter()
                .filter_map(|id| self.transfers.read().get(id))
                .filter(|t| matches!(t.status, TransferStatus::Requested | TransferStatus::Accepted | TransferStatus::InTransit))
                .cloned()
                .collect())
            .unwrap_or_default()
    }
}

impl Default for TransferManager {
    fn default() -> Self {
        Self::new(TransferConfig::default())
    }
}

use std::collections::HashMap;
use serde::{Deserialize, Serialize};