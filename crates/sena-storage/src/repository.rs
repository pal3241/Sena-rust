//! Repository records and SQLite implementations.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sena_core::{ActionId, AgentId, CoreError, TaskId};
use serde::{Deserialize, Serialize};
use sqlx::sqlite::SqlitePool;
use sqlx::Row;
use uuid::Uuid;

use crate::database::storage_error;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskRecord {
    pub id: TaskId,
    pub agent_id: AgentId,
    pub status: String,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionRecord {
    pub id: ActionId,
    pub agent_id: AgentId,
    pub action_type: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExperienceRecord {
    pub id: Uuid,
    pub agent_id: AgentId,
    pub summary: String,
    pub outcome: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KnowledgeRecord {
    pub id: Uuid,
    pub claim: String,
    pub confidence: f64,
    pub trust: f64,
    pub source: String,
    pub revoked: bool,
    pub created_at: DateTime<Utc>,
}

#[async_trait]
pub trait TaskRepository {
    async fn insert(&self, task: &TaskRecord) -> Result<(), CoreError>;
    async fn get(&self, id: TaskId) -> Result<Option<TaskRecord>, CoreError>;
    async fn list(&self) -> Result<Vec<TaskRecord>, CoreError>;
}

#[async_trait]
pub trait ActionRepository {
    async fn insert(&self, action: &ActionRecord) -> Result<(), CoreError>;
    async fn get(&self, id: ActionId) -> Result<Option<ActionRecord>, CoreError>;
}

#[async_trait]
pub trait ExperienceRepository {
    async fn insert(&self, experience: &ExperienceRecord) -> Result<(), CoreError>;
    async fn get(&self, id: Uuid) -> Result<Option<ExperienceRecord>, CoreError>;
}

#[async_trait]
pub trait KnowledgeRepository {
    async fn insert(&self, knowledge: &KnowledgeRecord) -> Result<(), CoreError>;
    async fn get(&self, id: Uuid) -> Result<Option<KnowledgeRecord>, CoreError>;
    async fn revoke(&self, id: Uuid) -> Result<(), CoreError>;
}

#[derive(Debug, Clone)]
pub struct SqliteTaskRepository {
    pool: SqlitePool,
}

impl SqliteTaskRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TaskRepository for SqliteTaskRepository {
    async fn insert(&self, task: &TaskRecord) -> Result<(), CoreError> {
        sqlx::query(
            "INSERT INTO tasks (id, agent_id, status, payload, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(task.id.to_string())
        .bind(task.agent_id.to_string())
        .bind(&task.status)
        .bind(task.payload.to_string())
        .bind(task.created_at.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(())
    }

    async fn get(&self, id: TaskId) -> Result<Option<TaskRecord>, CoreError> {
        let row = sqlx::query(
            "SELECT id, agent_id, status, payload, created_at FROM tasks WHERE id = ?1",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;

        row.map(row_to_task).transpose()
    }

    async fn list(&self) -> Result<Vec<TaskRecord>, CoreError> {
        let rows =
            sqlx::query("SELECT id, agent_id, status, payload, created_at FROM tasks ORDER BY created_at")
                .fetch_all(&self.pool)
                .await
                .map_err(storage_error)?;

        rows.into_iter().map(row_to_task).collect()
    }
}

fn row_to_task(row: sqlx::sqlite::SqliteRow) -> Result<TaskRecord, CoreError> {
    let id: String = row.get("id");
    let agent_id: String = row.get("agent_id");
    let payload: String = row.get("payload");
    let created_at: String = row.get("created_at");

    Ok(TaskRecord {
        id: TaskId::from_uuid(parse_uuid(&id, "task.id")?),
        agent_id: AgentId::from_uuid(parse_uuid(&agent_id, "task.agent_id")?),
        status: row.get("status"),
        payload: serde_json::from_str(&payload)
            .map_err(|error| CoreError::Serialization(error.to_string()))?,
        created_at: parse_time(&created_at)?,
    })
}

#[derive(Debug, Clone)]
pub struct SqliteActionRepository {
    pool: SqlitePool,
}

impl SqliteActionRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ActionRepository for SqliteActionRepository {
    async fn insert(&self, action: &ActionRecord) -> Result<(), CoreError> {
        sqlx::query(
            "INSERT INTO actions (id, agent_id, action_type, status, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(action.id.to_string())
        .bind(action.agent_id.to_string())
        .bind(&action.action_type)
        .bind(&action.status)
        .bind(action.created_at.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(())
    }

    async fn get(&self, id: ActionId) -> Result<Option<ActionRecord>, CoreError> {
        let row = sqlx::query(
            "SELECT id, agent_id, action_type, status, created_at FROM actions WHERE id = ?1",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;

        row.map(|row| {
            let id: String = row.get("id");
            let agent_id: String = row.get("agent_id");
            let created_at: String = row.get("created_at");
            Ok(ActionRecord {
                id: ActionId::from_uuid(parse_uuid(&id, "action.id")?),
                agent_id: AgentId::from_uuid(parse_uuid(&agent_id, "action.agent_id")?),
                action_type: row.get("action_type"),
                status: row.get("status"),
                created_at: parse_time(&created_at)?,
            })
        })
        .transpose()
    }
}

#[derive(Debug, Clone)]
pub struct SqliteExperienceRepository {
    pool: SqlitePool,
}

impl SqliteExperienceRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ExperienceRepository for SqliteExperienceRepository {
    async fn insert(&self, experience: &ExperienceRecord) -> Result<(), CoreError> {
        sqlx::query(
            "INSERT INTO experiences (id, agent_id, summary, outcome, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(experience.id.to_string())
        .bind(experience.agent_id.to_string())
        .bind(&experience.summary)
        .bind(&experience.outcome)
        .bind(experience.created_at.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(())
    }

    async fn get(&self, id: Uuid) -> Result<Option<ExperienceRecord>, CoreError> {
        let row = sqlx::query(
            "SELECT id, agent_id, summary, outcome, created_at FROM experiences WHERE id = ?1",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;

        row.map(|row| {
            let id: String = row.get("id");
            let agent_id: String = row.get("agent_id");
            let created_at: String = row.get("created_at");
            Ok(ExperienceRecord {
                id: parse_uuid(&id, "experience.id")?,
                agent_id: AgentId::from_uuid(parse_uuid(&agent_id, "experience.agent_id")?),
                summary: row.get("summary"),
                outcome: row.get("outcome"),
                created_at: parse_time(&created_at)?,
            })
        })
        .transpose()
    }
}

#[derive(Debug, Clone)]
pub struct SqliteKnowledgeRepository {
    pool: SqlitePool,
}

impl SqliteKnowledgeRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl KnowledgeRepository for SqliteKnowledgeRepository {
    async fn insert(&self, knowledge: &KnowledgeRecord) -> Result<(), CoreError> {
        sqlx::query(
            "INSERT INTO knowledge (id, claim, confidence, trust, source, revoked, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(knowledge.id.to_string())
        .bind(&knowledge.claim)
        .bind(knowledge.confidence)
        .bind(knowledge.trust)
        .bind(&knowledge.source)
        .bind(knowledge.revoked as i64)
        .bind(knowledge.created_at.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(())
    }

    async fn get(&self, id: Uuid) -> Result<Option<KnowledgeRecord>, CoreError> {
        let row = sqlx::query(
            "SELECT id, claim, confidence, trust, source, revoked, created_at FROM knowledge WHERE id = ?1",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await
        .map_err(storage_error)?;

        row.map(|row| {
            let id: String = row.get("id");
            let created_at: String = row.get("created_at");
            let revoked: i64 = row.get("revoked");
            Ok(KnowledgeRecord {
                id: parse_uuid(&id, "knowledge.id")?,
                claim: row.get("claim"),
                confidence: row.get("confidence"),
                trust: row.get("trust"),
                source: row.get("source"),
                revoked: revoked != 0,
                created_at: parse_time(&created_at)?,
            })
        })
        .transpose()
    }

    async fn revoke(&self, id: Uuid) -> Result<(), CoreError> {
        sqlx::query("UPDATE knowledge SET revoked = 1 WHERE id = ?1")
            .bind(id.to_string())
            .execute(&self.pool)
            .await
            .map_err(storage_error)?;
        Ok(())
    }
}

fn parse_uuid(value: &str, field: &str) -> Result<Uuid, CoreError> {
    Uuid::parse_str(value).map_err(|error| CoreError::invalid(field, error.to_string()))
}

fn parse_time(value: &str) -> Result<DateTime<Utc>, CoreError> {
    DateTime::parse_from_rfc3339(value)
        .map(|time| time.with_timezone(&Utc))
        .map_err(|error| CoreError::invalid("created_at", error.to_string()))
}
