//! Database abstraction for Sena storage.

use sqlx::{SqlitePool, Pool, Sqlite, Row};
use sena_core::identity::{AgentId, GroupId, TaskId, ExperienceId, KnowledgeId, StrategyId};
use sena_core::state::{AgentLocalState, GroupState};
use sena_core::error::CoreError;

/// Database connection pool.
pub type DatabasePool = Pool<Sqlite>;

/// Database manager.
pub struct DatabaseManager {
    pool: DatabasePool,
}

/// Initialize database connection.
pub async fn init_database(database_url: &str) -> Result<DatabasePool, CoreError> {
    let pool = SqlitePool::connect(database_url).await
        .map_err(|e| CoreError::DatabaseError(e.to_string()))?;
    
    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await
        .map_err(|e| CoreError::MigrationError(e.to_string()))?;

    Ok(pool)
}

impl DatabaseManager {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &DatabasePool {
        &self.pool
    }

    /// Save agent state.
    pub async fn save_agent_state(&self, state: &AgentLocalState) -> Result<(), CoreError> {
        // Serialize state to JSON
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

    /// Load agent state.
    pub async fn load_agent_state(&self, agent_id: &sena_core::identity::AgentId) -> Result<Option<AgentLocalState>, CoreError> {
        let row = sqlx::query(
            "SELECT state_json FROM agent_states WHERE agent_id = ?"
        )
        .bind(agent_id.to_string())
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

    /// Save group state.
    pub async fn save_group_state(&self, state: &GroupState) -> Result<(), CoreError> {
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

    /// Load group state.
    pub async fn load_group_state(&self, group_id: &sena_core::identity::GroupId) -> Result<Option<GroupState>, CoreError> {
        let row = sqlx::query(
            "SELECT state_json FROM group_states WHERE group_id = ?"
        )
        .bind(group_id.to_string())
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

    /// Save experience.
    pub async fn save_experience(&self, experience: &sena_core::experience::record::ExperienceRecord) -> Result<(), CoreError> {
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

    /// Load experiences for agent.
    pub async fn load_agent_experiences(&self, agent_id: &sena_core::identity::AgentId, limit: usize) -> Result<Vec<sena_core::experience::record::ExperienceRecord>, CoreError> {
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

    /// Save knowledge.
    pub async fn save_knowledge(&self, knowledge: &sena_core::state::KnowledgeEntry) -> Result<(), CoreError> {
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

    /// Load knowledge.
    pub async fn load_knowledge(&self, knowledge_id: &sena_core::identity::KnowledgeId) -> Result<Option<sena_core::state::KnowledgeEntry>, CoreError> {
        let row = sqlx::query(
            "SELECT kn_json FROM knowledge WHERE knowledge_id = ?"
        )
        .bind(knowledge_id.to_string())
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

    /// Save strategy.
    pub async fn save_strategy(&self, strategy: &sena_core::state::StrategyEntry) -> Result<(), CoreError> {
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

    /// Load strategy.
    pub async fn load_strategy(&self, strategy_id: &sena_core::identity::StrategyId) -> Result<Option<sena_core::state::StrategyEntry>, CoreError> {
        let row = sqlx::query(
            "SELECT strat_json FROM strategies WHERE strategy_id = ?"
        )
        .bind(strategy_id.to_string())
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
}