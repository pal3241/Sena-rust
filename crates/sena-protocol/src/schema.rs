//! Schema management for Sena protocol.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use schemars::{JsonSchema, schema_for};

/// Schema registry for protocol messages.
#[derive(Debug, Clone, Default)]
pub struct SchemaRegistry {
    schemas: HashMap<String, SchemaEntry>,
}

/// Schema entry with version info.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaEntry {
    pub name: String,
    pub version: u32,
    pub schema: serde_json::Value,
    pub description: String,
    pub deprecated: bool,
    pub replaced_by: Option<String>,
}

impl SchemaRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a schema for a type.
    pub fn register<T: JsonSchema>(&mut self, name: impl Into<String>, version: u32, description: impl Into<String>) {
        let schema = schema_for!(T);
        let schema_json = serde_json::to_value(schema).unwrap_or(serde_json::Value::Null);

        self.schemas.insert(name.into(), SchemaEntry {
            name: name.into(),
            version,
            schema: schema_json,
            description: description.into(),
            deprecated: false,
            replaced_by: None,
        });
    }

    /// Register a schema with custom JSON.
    pub fn register_raw(
        &mut self,
        name: impl Into<String>,
        version: u32,
        schema: serde_json::Value,
        description: impl Into<String>,
    ) {
        self.schemas.insert(name.into(), SchemaEntry {
            name: name.into(),
            version,
            schema,
            description: description.into(),
            deprecated: false,
            replaced_by: None,
        });
    }

    /// Get a schema by name.
    pub fn get(&self, name: &str) -> Option<&SchemaEntry> {
        self.schemas.get(name)
    }

    /// Get the latest version of a schema.
    pub fn get_latest(&self, name: &str) -> Option<&SchemaEntry> {
        self.schemas.values()
            .filter(|s| s.name == name && !s.deprecated)
            .max_by_key(|s| s.version)
    }

    /// List all schema names.
    pub fn list(&self) -> Vec<&str> {
        self.schemas.keys().map(|s| s.as_str()).collect()
    }

    /// Deprecate a schema version.
    pub fn deprecate(&mut self, name: &str, version: u32, replaced_by: Option<String>) -> bool {
        if let Some(entry) = self.schemas.get_mut(&format!("{}_v{}", name, version)) {
            entry.deprecated = true;
            entry.replaced_by = replaced_by;
            true
        } else {
            false
        }
    }

    /// Check if a schema is compatible with another version.
    pub fn is_compatible(&self, name: &str, version: u32, other_version: u32) -> bool {
        // Simple semantic versioning: major version must match
        let major = version / 100;
        let other_major = other_version / 100;
        major == other_major
    }

    /// Export all schemas as JSON.
    pub fn export(&self) -> serde_json::Value {
        serde_json::to_value(&self.schemas).unwrap_or(serde_json::Value::Null)
    }
}

/// Protocol schema definitions.
pub mod schemas {
    use super::*;
    use crate::envelope::*;

    /// Register all protocol schemas.
    pub fn register_all(registry: &mut SchemaRegistry) {
        // Envelope schemas
        registry.register::<EnvelopeHeader>("envelope_header", 1, "Message envelope header");
        registry.register::<Envelope<serde_json::Value>>("envelope", 1, "Generic message envelope");

        // Event schemas
        registry.register::<sena_core::event::EventBase>("event_base", 1, "Base event structure");
        registry.register::<sena_core::event::AgentEvent>("agent_event", 1, "Agent lifecycle events");
        registry.register::<sena_core::event::TaskEvent>("task_event", 1, "Task lifecycle events");
        registry.register::<sena_core::event::GroupEvent>("group_event", 1, "Group lifecycle events");
        registry.register::<sena_core::event::HelpEvent>("help_event", 1, "Help & assistance events");
        registry.register::<sena_core::event::HandoffEvent>("handoff_event", 1, "Task handoff events");
        registry.register::<sena_core::event::CommunicationEvent>("communication_event", 1, "Communication events");
        registry.register::<sena_core::event::ResourceEvent>("resource_event", 1, "Resource coordination events");
        registry.register::<sena_core::event::KnowledgeEvent>("knowledge_event", 1, "Knowledge management events");
        registry.register::<sena_core::event::StrategyEvent>("strategy_event", 1, "Strategy learning events");
        registry.register::<sena_core::event::ExperienceEvent>("experience_event", 1, "Experience capture events");

        // Command schemas
        registry.register::<sena_core::command::CommandBase>("command_base", 1, "Base command structure");
        registry.register::<sena_core::command::AgentCommand>("agent_command", 1, "Agent commands");
        registry.register::<sena_core::command::GroupCommand>("group_command", 1, "Group commands");
        registry.register::<sena_core::command::HiveCommand>("hive_command", 1, "Hive commands");

        // Query schemas
        registry.register::<crate::envelope::QueryPayload>("query_payload", 1, "Query payloads");
        registry.register::<crate::envelope::QueryResponsePayload>("query_response", 1, "Query responses");

        // Protocol schemas
        registry.register::<Handshake>("handshake", 1, "Protocol handshake");
        registry.register::<HandshakeAck>("handshake_ack", 1, "Handshake acknowledgment");
        registry.register::<ProtocolError>("protocol_error", 1, "Protocol error");
    }
}

/// Schema migration support.
pub mod migration {
    use super::*;
    use std::collections::HashMap;

    /// Migration function type.
    pub type MigrationFn = Box<dyn Fn(&mut serde_json::Value) -> Result<(), MigrationError> + Send + Sync>;

    /// Migration error.
    #[derive(Debug, thiserror::Error)]
    pub enum MigrationError {
        #[error("Migration failed: {0}")]
        Failed(String),

        #[error("Unsupported version: {from} -> {to}")]
        UnsupportedVersion { from: u32, to: u32 },

        #[error("Data corruption: {0}")]
        Corruption(String),
    }

    /// Schema migrator for version upgrades.
    pub struct SchemaMigrator {
        migrations: HashMap<(String, u32, u32), MigrationFn>,
    }

    impl SchemaMigrator {
        pub fn new() -> Self {
            Self {
                migrations: HashMap::new(),
            }
        }

        /// Register a migration from one version to another.
        pub fn register_migration(
            &mut self,
            schema_name: impl Into<String>,
            from_version: u32,
            to_version: u32,
            migration: MigrationFn,
        ) {
            self.migrations.insert((schema_name.into(), from_version, to_version), migration);
        }

        /// Migrate data from one version to another.
        pub fn migrate(
            &self,
            schema_name: &str,
            from_version: u32,
            to_version: u32,
            data: &mut serde_json::Value,
        ) -> Result<(), MigrationError> {
            if from_version == to_version {
                return Ok(());
            }

            let key = (schema_name.to_string(), from_version, to_version);
            if let Some(migration) = self.migrations.get(&key) {
                migration(data)?;
                return Ok(());
            }

            // Try chained migrations
            let mut current = from_version;
            let mut current_data = data.clone();

            while current < to_version {
                let next = current + 1; // Assume sequential versions
                let key = (schema_name.to_string(), current, next);
                if let Some(migration) = self.migrations.get(&key) {
                    migration(&mut current_data)?;
                    current = next;
                } else {
                    return Err(MigrationError::UnsupportedVersion {
                        from: current,
                        to: next,
                    });
                }
            }

            *data = current_data;
            Ok(())
        }
    }

    impl Default for SchemaMigrator {
        fn default() -> Self {
            Self::new()
        }
    }
}