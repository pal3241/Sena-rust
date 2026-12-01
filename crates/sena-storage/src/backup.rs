//! Backup and restore for Sena storage.

use std::path::Path;
use sqlx::{Pool, Sqlite};
use std::fs;
use std::io;
use chrono::Utc;

/// Backup manager.
pub struct BackupManager {
    pool: sqlx::Pool<Sqlite>,
    backup_dir: String,
    config: BackupConfig,
}

/// Backup configuration.
#[derive(Debug, Clone)]
pub struct BackupConfig {
    pub backup_dir: String,
    pub interval_hours: u32,
    pub retention_days: u32,
    pub compression: bool,
}

impl Default for BackupConfig {
    fn default() -> Self {
        Self {
            backup_dir: "./backups".to_string(),
            interval_hours: 24,
            retention_days: 30,
            compression: true,
        }
    }
}

impl BackupManager {
    pub fn new(pool: sqlx::Pool<Sqlite>, config: BackupConfig) -> Self {
        Self {
            pool,
            backup_dir: config.backup_dir.clone(),
            config,
        }
    }

    /// Create a full backup.
    pub async fn backup(&self) -> Result<BackupInfo, BackupError> {
        let timestamp = Utc::now().format("%Y%m%d_%H%M%S").to_string();
        let filename = format!("sena_backup_{}.sqlite", timestamp);
        let path = Path::new(&self.config.backup_dir).join(&filename);

        // Ensure backup directory exists
        fs::create_dir_all(&self.config.backup_dir)?;

        // Copy database file
        // For SQLite, we can use the backup API or just copy the file
        // In real implementation, would use SQLite backup API
        let db_path = self.get_database_path();
        fs::copy(&db_path, &path)?;

        // Compress if enabled
        let final_path = if self.config.compression {
            let compressed_path = path.with_extension("sqlite.gz");
            self.compress_file(&path, &compressed_path)?;
            fs::remove_file(&path)?;
            compressed_path
        } else {
            path
        };

        let size = fs::metadata(&final_path)?.len();

        Ok(BackupInfo {
            path: final_path,
            size,
            created_at: Utc::now(),
            compressed: self.config.compression,
        })
    }

    fn get_database_path(&self) -> String {
        // In real implementation, would extract from pool
        "./sena.db".to_string()
    }

    fn compress_file(&self, src: &Path, dst: &Path) -> io::Result<()> {
        use flate2::write::GzEncoder;
        use flate2::Compression;
        use std::io::{Read, Write};

        let mut src_file = fs::File::open(src)?;
        let dst_file = fs::File::create(dst)?;
        let mut encoder = GzEncoder::new(dst_file, Compression::default());
        let mut buffer = Vec::new();
        src_file.read_to_end(&mut buffer)?;
        encoder.write_all(&buffer)?;
        encoder.finish()?;
        Ok(())
    }

    /// Restore from backup.
    pub async fn restore(&self, backup_path: &Path) -> Result<(), BackupError> {
        // Decompress if needed
        let db_path = self.get_database_path();
        let temp_path = if backup_path.extension().and_then(|s| s.to_str()) == Some("gz") {
            let temp = Path::new(&self.config.backup_dir).join("restore_temp.sqlite");
            self.decompress_file(backup_path, &temp)?;
            temp
        } else {
            backup_path.to_path_buf()
        };

        // Stop pool connections (in real implementation)
        // Copy backup to database
        fs::copy(&temp, &db_path)?;

        // Clean up temp file if created
        if temp != backup_path {
            fs::remove_file(&temp)?;
        }

        Ok(())
    }

    fn decompress_file(&self, src: &Path, dst: &Path) -> io::Result<()> {
        use flate2::read::GzDecoder;
        use std::io::{Read, Write};

        let src_file = fs::File::open(src)?;
        let mut decoder = GzDecoder::new(src_file);
        let mut dst_file = fs::File::create(dst)?;
        let mut buffer = Vec::new();
        decoder.read_to_end(&mut buffer)?;
        dst_file.write_all(&buffer)?;
        Ok(())
    }

    /// List available backups.
    pub fn list_backups(&self) -> Result<Vec<BackupInfo>, BackupError> {
        let mut backups = Vec::new();
        let dir = fs::read_dir(&self.config.backup_dir)?;

        for entry in dir {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("sqlite") || 
               path.extension().and_then(|s| s.to_str()) == Some("gz") {
                let metadata = fs::metadata(&path)?;
                backups.push(BackupInfo {
                    path: path.clone(),
                    size: metadata.len(),
                    created_at: metadata.created()?.into(),
                    compressed: path.extension().and_then(|s| s.to_str()) == Some("gz"),
                });
            }
        }

        // Sort by creation time (newest first)
        backups.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(backups)
    }

    /// Clean old backups.
    pub fn cleanup_old(&self) -> Result<usize, BackupError> {
        let backups = self.list_backups()?;
        let cutoff = Utc::now() - chrono::Duration::days(self.config.retention_days as i64);
        let mut removed = 0;

        for backup in backups {
            if backup.created_at < cutoff {
                fs::remove_file(&backup.path)?;
                removed += 1;
            }
        }

        Ok(removed)
    }
}

/// Backup information.
#[derive(Debug, Clone)]
pub struct BackupInfo {
    pub path: std::path::PathBuf,
    pub size: u64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub compressed: bool,
}

/// Backup error.
#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("Database error: {0}")]
    Database(String),
    #[error("Compression error: {0}")]
    Compression(String),
    #[error("Backup not found: {0}")]
    NotFound(String),
}