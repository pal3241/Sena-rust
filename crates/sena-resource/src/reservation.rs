//! Resource reservation system.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use sena_core::identity::{AgentId, GroupId, TaskId, ReservationId};
use sena_core::event::ItemIdentifier;
use sena_core::error::CoreError;

/// Resource reservation manager.
pub struct ReservationManager {
    reservations: Arc<RwLock<HashMap<ReservationId, Reservation>>>,
    agent_reservations: Arc<RwLock<HashMap<AgentId, Vec<ReservationId>>>>,
    group_reservations: Arc<RwLock<HashMap<GroupId, Vec<ReservationId>>>>,
    config: ReservationConfig,
}

/// Reservation configuration.
#[derive(Debug, Clone)]
pub struct ReservationConfig {
    pub default_timeout_secs: u64,
    pub max_reservations_per_agent: usize,
}

impl Default for ReservationConfig {
    fn default() -> Self {
        Self {
            default_timeout_secs: 300,
            max_reservations_per_agent: 10,
        }
    }
}

/// Reservation status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReservationStatus {
    Requested,
    Reserved,
    Active,
    Fulfilled,
    Expired,
    Cancelled,
    Failed,
}

/// Reservation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reservation {
    pub reservation_id: ReservationId,
    pub agent_id: AgentId,
    pub group_id: Option<GroupId>,
    pub task_id: Option<TaskId>,
    pub item: ItemIdentifier,
    pub amount: u32,
    pub status: ReservationStatus,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub fulfilled_at: Option<chrono::DateTime<chrono::Utc>>,
    pub priority: sena_core::identity::Priority,
}

impl ReservationManager {
    pub fn new(config: ReservationConfig) -> Self {
        Self {
            reservations: Arc::new(RwLock::new(HashMap::new())),
            agent_reservations: Arc::new(RwLock::new(HashMap::new())),
            group_reservations: Arc::new(RwLock::new(HashMap::new())),
            config,
        }
    }

    /// Create a reservation.
    pub fn reserve(
        &self,
        agent_id: AgentId,
        group_id: Option<GroupId>,
        task_id: Option<TaskId>,
        item: ItemIdentifier,
        amount: u32,
        duration_secs: Option<u64>,
        priority: sena_core::identity::Priority,
    ) -> Result<ReservationId, CoreError> {
        let reservation_id = ReservationId::new();
        let now = chrono::Utc::now();
        let expires_at = now + chrono::Duration::seconds(duration_secs.unwrap_or(self.config.default_timeout_secs) as i64);

        let reservation = Reservation {
            reservation_id,
            agent_id,
            group_id,
            task_id,
            item,
            amount,
            status: ReservationStatus::Requested,
            created_at: now,
            expires_at,
            fulfilled_at: None,
            priority,
        };

        self.reservations.write().insert(reservation_id, reservation.clone());
        self.agent_reservations.write().entry(agent_id).or_default().push(reservation_id);
        if let Some(gid) = group_id {
            self.group_reservations.write().entry(gid).or_default().push(reservation_id);
        }

        // Auto-confirm if items available
        // In real implementation, would check inventory

        Ok(reservation_id)
    }

    /// Confirm reservation (items allocated).
    pub fn confirm(&self, reservation_id: &ReservationId) -> Result<(), CoreError> {
        let mut reservations = self.reservations.write();
        if let Some(res) = reservations.get_mut(reservation_id) {
            res.status = ReservationStatus::Reserved;
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "reservation_id".to_string(),
                reason: "Reservation not found".to_string(),
            })
        }
    }

    /// Fulfill reservation (items delivered).
    pub fn fulfill(&self, reservation_id: &ReservationId) -> Result<(), CoreError> {
        let mut reservations = self.reservations.write();
        if let Some(res) = reservations.get_mut(reservation_id) {
            res.status = ReservationStatus::Fulfilled;
            res.fulfilled_at = Some(chrono::Utc::now());
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "reservation_id".to_string(),
                reason: "Reservation not found".to_string(),
            })
        }
    }

    /// Cancel reservation.
    pub fn cancel(&self, reservation_id: &ReservationId) -> Result<(), CoreError> {
        let mut reservations = self.reservations.write();
        if let Some(res) = reservations.get_mut(reservation_id) {
            res.status = ReservationStatus::Cancelled;
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "reservation_id".to_string(),
                reason: "Reservation not found".to_string(),
            })
        }
    }

    /// Expire old reservations.
    pub fn expire_old(&self) -> Vec<ReservationId> {
        let now = chrono::Utc::now();
        let mut expired = Vec::new();

        let mut reservations = self.reservations.write();
        for (id, res) in reservations.iter_mut() {
            if res.expires_at < now && matches!(res.status, ReservationStatus::Requested | ReservationStatus::Reserved) {
                res.status = ReservationStatus::Expired;
                expired.push(*id);
            }
        }

        expired
    }

    /// Get reservation.
    pub fn get(&self, reservation_id: &ReservationId) -> Option<Reservation> {
        self.reservations.read().get(reservation_id).cloned()
    }

    /// Get agent reservations.
    pub fn get_agent_reservations(&self, agent_id: &AgentId) -> Vec<Reservation> {
        self.agent_reservations.read()
            .get(agent_id)
            .map(|ids| ids.iter().filter_map(|id| self.reservations.read().get(id).cloned()).collect())
            .unwrap_or_default()
    }

    /// Get group reservations.
    pub fn get_group_reservations(&self, group_id: &GroupId) -> Vec<Reservation> {
        self.group_reservations.read()
            .get(group_id)
            .map(|ids| ids.iter().filter_map(|id| self.reservations.read().get(id).cloned()).collect())
            .unwrap_or_default()
    }
}

impl Default for ReservationManager {
    fn default() -> Self {
        Self::new(ReservationConfig::default())
    }
}

use std::collections::HashMap;
use serde::{Deserialize, Serialize};