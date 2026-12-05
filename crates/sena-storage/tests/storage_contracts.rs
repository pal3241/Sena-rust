//! Contract tests for SQLite migrations, repositories, and backup.

use chrono::Utc;
use sena_core::{ActionId, AgentId, TaskId};
use sena_storage::{
    ActionRecord, ActionRepository, Database, ExperienceRecord, ExperienceRepository,
    KnowledgeRecord, KnowledgeRepository, TaskRecord, TaskRepository,
};
use uuid::Uuid;

async fn memory_db() -> Database {
    Database::connect("sqlite::memory:").await.unwrap()
}

fn temp_path(prefix: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("{prefix}-{}.db", Uuid::now_v7()))
}

#[tokio::test]
async fn migrations_create_the_schema() {
    let db = memory_db().await;
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'tasks'",
    )
    .fetch_one(db.pool())
    .await
    .unwrap();
    assert_eq!(count, 1);
}

#[tokio::test]
async fn task_roundtrips() {
    let db = memory_db().await;
    let repo = db.task_repository();
    let task = TaskRecord {
        id: TaskId::new(),
        agent_id: AgentId::new(),
        status: "pending".to_string(),
        payload: serde_json::json!({ "kind": "gather" }),
        created_at: Utc::now(),
    };

    repo.insert(&task).await.unwrap();
    let loaded = repo.get(task.id).await.unwrap().unwrap();
    assert_eq!(loaded.status, "pending");
    assert_eq!(loaded.payload["kind"], "gather");
    assert_eq!(repo.list().await.unwrap().len(), 1);
}

#[tokio::test]
async fn action_roundtrips() {
    let db = memory_db().await;
    let repo = db.action_repository();
    let action = ActionRecord {
        id: ActionId::new(),
        agent_id: AgentId::new(),
        action_type: "move_to".to_string(),
        status: "running".to_string(),
        created_at: Utc::now(),
    };

    repo.insert(&action).await.unwrap();
    let loaded = repo.get(action.id).await.unwrap().unwrap();
    assert_eq!(loaded.action_type, "move_to");
    assert_eq!(loaded.status, "running");
}

#[tokio::test]
async fn experience_roundtrips() {
    let db = memory_db().await;
    let repo = db.experience_repository();
    let experience = ExperienceRecord {
        id: Uuid::now_v7(),
        agent_id: AgentId::new(),
        summary: "mined three logs".to_string(),
        outcome: "success".to_string(),
        created_at: Utc::now(),
    };

    repo.insert(&experience).await.unwrap();
    let loaded = repo.get(experience.id).await.unwrap().unwrap();
    assert_eq!(loaded.summary, "mined three logs");
    assert_eq!(loaded.outcome, "success");
}

#[tokio::test]
async fn knowledge_roundtrips_and_can_be_revoked() {
    let db = memory_db().await;
    let repo = db.knowledge_repository();
    let knowledge = KnowledgeRecord {
        id: Uuid::now_v7(),
        claim: "the village is north".to_string(),
        confidence: 0.7,
        trust: 0.5,
        source: "observation".to_string(),
        revoked: false,
        created_at: Utc::now(),
    };

    repo.insert(&knowledge).await.unwrap();
    repo.revoke(knowledge.id).await.unwrap();
    let loaded = repo.get(knowledge.id).await.unwrap().unwrap();
    assert!(loaded.revoked);
}

#[tokio::test]
async fn backup_creates_a_file() {
    let source_path = temp_path("sena-backup-source");
    let backup_path = temp_path("sena-backup-output");
    let db = Database::connect(&format!("sqlite:{}", source_path.display()))
        .await
        .unwrap();

    let task = TaskRecord {
        id: TaskId::new(),
        agent_id: AgentId::new(),
        status: "pending".to_string(),
        payload: serde_json::json!({}),
        created_at: Utc::now(),
    };
    db.task_repository().insert(&task).await.unwrap();

    db.backup_to(&backup_path).await.unwrap();
    let metadata = std::fs::metadata(&backup_path).unwrap();
    assert!(metadata.len() > 0);

    let _ = std::fs::remove_file(source_path);
    let _ = std::fs::remove_file(backup_path);
}
