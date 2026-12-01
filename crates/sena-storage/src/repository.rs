//! Repository pattern for Sena storage.

use sqlx::{Pool, Sqlite, Row};
use sena_core::identity::{AgentId, GroupId, TaskId, ExperienceId, KnowledgeId, StrategyId};
use sena_core::state::{AgentLocalState, GroupState};
use sena_core::error::CoreError;

/// Generic repository trait.
pub trait Repository<T, ID> {
    async fn save(&self, entity: &T) -> Result<(), CoreError>;
    async fn find_by_id(&self, id: &ID) -> Result<Option<T>, CoreError>;
    async fn delete(&self, id: &ID) -> Result<(), CoreError>;
    async fn find_all(&self) -> Result<Vec<T>, CoreError>;
}

/// Agent state repository.
pub struct AgentStateRepository {
    pool: sqlx::Pool<sqlx::Sqlite>,
}

impl AgentStateRepository {
    pub fn new(pool: sqlx::Pool<sqlx::Sqlite>) -> Self {
        Self { pool }
    }
}

impl Repository<AgentLocalState, AgentId> for AgentStateRepository {
    async fn save(&self, state: &AgentLocalState) -> Result<(), CoreError> {
        let state_json = serde_json::to_string(state)
            .map_err(|e| CoreError::SerializationError(e.to_string()))?;

        sqlx::query(
            "INSERT OR REPLACE INTO agent_states (agent_id, state_json, updated_at) VALUES (?, ?, ?)"
        )
        .bind(state.agent_id.to_string())
        .bind(state_json)
        .bind(chrono::Utc::now())
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    async fn find_by_id(&self, id: &AgentId) -> Result<Option<AgentLocalState>, CoreError> {
        let row = sqlx::query(
            "SELECT state_json FROM agent_states WHERE agent_id = ?"
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        if let Some(row) = row {
            let state_json: String = row.get("state_json");
            let state = serde_json::from_str(&state_json)
                .map_err(|e| CoreError::DeserializationError(e.to_string()))?;
            Ok(Some(state))
        } else {
            Ok(None)
        }
    }

    async fn delete(&self, id: &AgentId) -> Result<(), CoreError> {
        sqlx::query("DELETE FROM agent_states WHERE agent_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(|e| CoreError::DatabaseError(e.to_string()))?;
        Ok(())
    }

    async fn find_all(&self) -> Result<Vec<AgentLocalState>, CoreError> {
        let rows = sqlx::query("SELECT state_json FROM agent_states")
            .fetch_all(&self.pool)
            .await
            .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        let mut states = Vec::new();
        for row in rows {
            let state_json: String = row.get("state_json");
            let state = serde_json::from_str(&state_json)
                .map_err(|e| CoreError::DeserializationError(e.to_string()))?;
            states.push(state);
        }
        Ok(states)
    }
}

/// Group state repository.
pub struct GroupStateRepository {
    pool: sqlx::Pool<sqlx::Sqlite>,
}

impl GroupStateRepository {
    pub fn new(pool: sqlx::Pool<sqlx::Sqlite>) -> Self {
        Self { pool }
    }
}

impl Repository<GroupState, GroupId> for GroupStateRepository {
    async fn save(&self, state: &GroupState) -> Result<(), CoreError> {
        let state_json = serde_json::to_string(state)
            .map_err(|e| CoreError::SerializationError(e.to_string()))?;

        sqlx::query(
            "INSERT OR REPLACE INTO group_states (group_id, state_json, updated_at) VALUES (?, ?, ?)"
        )
        .bind(state.group_id.to_string())
        .bind(state_json)
        .bind(chrono::Utc::now())
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    async fn find_by_id(&self, id: &GroupId) -> Result<Option<GroupState>, CoreError> {
        let row = sqlx::query(
            "SELECT state_json FROM group_states WHERE group_id = ?"
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        if let Some(row) = row {
            let state_json: String = row.get("state_json");
            let state = serde_json::from_str(&state_json)
                .map_err(|e| CoreError::DeserializationError(e.to_string()))?;
            Ok(Some(state))
        } else {
            Ok(None)
        }
    }

    async fn delete(&self, id: &GroupId) -> Result<(), CoreError> {
        sqlx::query("DELETE FROM group_states WHERE group_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(|e| CoreError::DatabaseError(e.to_string()))?;
        Ok(())
    }

    async fn find_all(&self) -> Result<Vec<GroupState>, CoreError> {
        let rows = sqlx::query("SELECT state_json FROM group_states")
            .fetch_all(&self.pool)
            .await
            .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        let mut states = Vec::new();
        for row in rows {
            let state_json: String = row.get("state_json");
            let state = serde_json::from_str(&state_json)
                .map_err(|e| CoreError::DeserializationError(e.to_string()))?;
            states.push(state);
        }
        Ok(states)
    }
}

/// Experience repository.
pub struct ExperienceRepository {
    pool: sqlx::Pool<sqlx::Sqlite>,
}

impl ExperienceRepository {
    pub fn new(pool: sqlx::Pool<sqlx::Sqlite>) -> Self {
        Self { pool }
    }

    pub async fn save(&self, experience: &sena_core::experience::record::ExperienceRecord) -> Result<(), CoreError> {
        let exp_json = serde_json::to_string(experience)
            .map_err(|e| CoreError::SerializationError(e.to_string()))?;

        sqlx::query(
            "INSERT INTO experiences (experience_id, agent_id, group_id, task_id, exp_json, created_at) VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind(experience.experience_id.to_string())
        .bind(experience.agent_id.to_string())
        .bind(experience.group_id.map(|g| g.to_string()))
        .bind(experience.task_id.map(|t| t.to_string()))
        .bind(exp_json)
        .bind(experience.timestamp)
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub async fn find_by_id(&self, id: &sena_core::identity::ExperienceId) -> Result<Option<sena_core::experience::record::ExperienceRecord>, CoreError> {
        let row = sqlx::query(
            "SELECT exp_json FROM experiences WHERE experience_id = ?"
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        if let Some(row) = row {
            let exp_json: String = row.get("exp_json");
            let exp = serde_json::from_str(&exp_json)
                .map_err(|e| CoreError::DeserializationError(e.to_string()))?;
            Ok(Some(exp))
        } else {
            Ok(None)
        }
    }

    pub async fn find_by_agent(&self, agent_id: &sena_core::identity::AgentId, limit: usize) -> Result<Vec<sena_core::experience::record::ExperienceRecord>, CoreError> {
        let rows = sqlx::query(
            "SELECT exp_json FROM experiences WHERE agent_id = ? ORDER BY created_at DESC LIMIT ?"
        )
        .bind(agent_id.to_string())
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        let mut experiences = Vec::new();
        for row in rows {
            let exp_json: String = row.get("exp_json");
            let exp = serde_json::from_str(&exp_json)
                .map_err(|e| CoreError::DeserializationError(e.to_string()))?;
            experiences.push(exp);
        }
        Ok(experiences)
    }
}

/// Knowledge repository.
pub struct KnowledgeRepository {
    pool: sqlx::Pool<sqlx::Sqlite>,
}

impl KnowledgeRepository {
    pub fn new(pool: sqlx::Pool<sqlx::Sqlite>) -> Self {
        Self { pool }
    }

    pub async fn save(&self, knowledge: &sena_core::state::KnowledgeEntry) -> Result<(), CoreError> {
        let kn_json = serde_json::to_string(knowledge)
            .map_err(|e| CoreError::SerializationError(e.to_string()))?;

        sqlx::query(
            "INSERT OR REPLACE INTO knowledge (knowledge_id, kn_json, updated_at) VALUES (?, ?, ?)"
        )
        .bind(knowledge.knowledge_id.to_string())
        .bind(kn_json)
        .bind(chrono::Utc::now())
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub async fn find_by_id(&self, id: &sena_core::identity::KnowledgeId) -> Result<Option<sena_core::state::KnowledgeEntry>, CoreError> {
        let row = sqlx::query(
            "SELECT kn_json FROM knowledge WHERE knowledge_id = ?"
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        if let Some(row) = row {
            let kn_json: String = row.get("kn_json");
            let kn = serde_json::from_str(&kn_json)
                .map_err(|e| CoreError::DeserializationError(e.to_string()))?;
            Ok(Some(kn))
        } else {
            Ok(None)
        }
    }

    pub async fn find_all_validated(&self, limit: usize) -> Result<Vec<sena_core::state::KnowledgeEntry>, CoreError> {
        let rows = sqlx::query(
            "SELECT kn_json FROM knowledge WHERE status = 'Validated' OR status = 'Trusted' ORDER BY updated_at DESC LIMIT ?"
        )
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        let mut knowledge = Vec::new();
        for row in rows {
            let kn_json: String = row.get("kn_json");
            let kn = serde_json::from_str(&kn_json)
                .map_err(|e| CoreError::DeserializationError(e.to_string()))?;
            knowledge.push(kn);
        }
        Ok(knowledge)
    }
}

/// Strategy repository.
pub struct StrategyRepository {
    pool: sqlx::Pool<sqlx::Sqlite>,
}

impl StrategyRepository {
    pub fn new(pool: sqlx::Pool<sqlx::Sqlite>) -> Self {
        Self { pool }
    }

    pub async fn save(&self, strategy: &sena_core::state::StrategyEntry) -> Result<(), CoreError> {
        let strat_json = serde_json::to_string(strategy)
            .map_err(|e| CoreError::SerializationError(e.to_string()))?;

        sqlx::query(
            "INSERT OR REPLACE INTO strategies (strategy_id, strat_json, updated_at) VALUES (?, ?, ?)"
        )
        .bind(strategy.strategy_id.to_string())
        .bind(strat_json)
        .bind(chrono::Utc::now())
        .execute(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub async fn find_by_id(&self, id: &sena_core::identity::StrategyId) -> Result<Option<sena_core::state::StrategyEntry>, CoreError> {
        let row = sqlx::query(
            "SELECT strat_json FROM strategies WHERE strategy_id = ?"
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        if let Some(row) = row {
            let strat_json: String = row.get("strat_json");
            let strat = serde_json::from_str(&strat_json)
                .map_err(|e| CoreError::DeserializationError(e.to_string()))?;
            Ok(Some(strat))
        } else {
            Ok(None)
        }
    }

    pub async fn find_all_validated(&self, limit: usize) -> Result<Vec<sena_core::state::StrategyEntry>, CoreError> {
        let rows = sqlx::query(
            "SELECT strat_json FROM strategies WHERE validation_status = 'Validated' OR validation_status = 'Approved' ORDER BY updated_at DESC LIMIT ?"
        )
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;

        let mut strategies = Vec::new();
        for row in rows {
            let strat_json: String = row.get("strat_json");
            let strat = serde_json::from_str(&strat_json)
                .map_err(|e| CoreError::DeserializationError(e.to_string()))?;
            strategies.push(strat);
        }
        Ok(strategies)
    }
}