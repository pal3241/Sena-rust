//! Database connection, migrations, and backup.

use std::path::Path;
use std::str::FromStr;

use sena_core::CoreError;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};

use crate::repository::{
    SqliteActionRepository, SqliteExperienceRepository, SqliteKnowledgeRepository,
    SqliteTaskRepository,
};

#[derive(Debug, Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn connect(url: &str) -> Result<Self, CoreError> {
        let max_connections = if url.contains(":memory:") { 1 } else { 5 };
        let options = SqliteConnectOptions::from_str(url)
            .map_err(storage_error)?
            .create_if_missing(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(max_connections)
            .connect_with(options)
            .await
            .map_err(storage_error)?;

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(|error| CoreError::Storage(error.to_string()))?;

        Ok(Self { pool })
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub fn task_repository(&self) -> SqliteTaskRepository {
        SqliteTaskRepository::new(self.pool.clone())
    }

    pub fn action_repository(&self) -> SqliteActionRepository {
        SqliteActionRepository::new(self.pool.clone())
    }

    pub fn experience_repository(&self) -> SqliteExperienceRepository {
        SqliteExperienceRepository::new(self.pool.clone())
    }

    pub fn knowledge_repository(&self) -> SqliteKnowledgeRepository {
        SqliteKnowledgeRepository::new(self.pool.clone())
    }

    /// Consistent online backup using SQLite's `VACUUM INTO`.
    pub async fn backup_to(&self, path: &Path) -> Result<(), CoreError> {
        let path = path
            .to_str()
            .ok_or_else(|| CoreError::invalid("backup_path", "must be valid UTF-8"))?;

        // SQLite does not accept a bound parameter for VACUUM INTO on all
        // versions, so the path is embedded as a quoted literal.
        let escaped = path.replace('\'', "''");
        let statement = format!("VACUUM INTO '{escaped}'");
        sqlx::query(&statement)
            .execute(&self.pool)
            .await
            .map_err(storage_error)?;

        Ok(())
    }
}

pub(crate) fn storage_error(error: sqlx::Error) -> CoreError {
    CoreError::Storage(error.to_string())
}
