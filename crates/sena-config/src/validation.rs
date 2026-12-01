//! Configuration validation for Sena.

use std::collections::HashSet;
use crate::settings::*;
use crate::error::ConfigError;

/// Configuration validator.
pub struct ConfigValidator {
    strict_mode: bool,
}

impl ConfigValidator {
    pub fn new() -> Self {
        Self {
            strict_mode: false,
        }
    }

    pub fn with_strict_mode(mut self, strict: bool) -> Self {
        self.strict_mode = strict;
        self
    }

    /// Validate the entire configuration.
    pub fn validate(&self, config: &SenaConfig) -> Result<(), ConfigError> {
        self.validate_minecraft(&config.minecraft)?;
        self.validate_agent(&config.agent)?;
        self.validate_group(&config.group)?;
        self.validate_hive(&config.hive)?;
        self.validate_llm(&config.llm)?;
        self.validate_storage(&config.storage)?;
        self.validate_safety(&config.safety)?;
        self.validate_observability(&config.observability)?;
        self.validate_runtime(&config.runtime)?;
        self.validate_networking(&config.networking)?;
        self.validate_cross_references(config)?;
        Ok(())
    }

    fn validate_minecraft(&self, config: &MinecraftConfig) -> Result<(), ConfigError> {
        if config.server_address.is_empty() {
            return Err(ConfigError::InvalidValue {
                field: "minecraft.server_address".to_string(),
                reason: "Server address cannot be empty".to_string(),
            });
        }

        if config.server_port == 0 {
            return Err(ConfigError::InvalidValue {
                field: "minecraft.server_port".to_string(),
                reason: "Server port must be > 0".to_string(),
            });
        }

        if config.username.is_empty() {
            return Err(ConfigError::InvalidValue {
                field: "minecraft.username".to_string(),
                reason: "Username cannot be empty".to_string(),
            });
        }

        if config.username.len() > 16 {
            return Err(ConfigError::InvalidValue {
                field: "minecraft.username".to_string(),
                reason: "Username cannot exceed 16 characters".to_string(),
            });
        }

        if config.connection_timeout_secs == 0 {
            return Err(ConfigError::InvalidValue {
                field: "minecraft.connection_timeout_secs".to_string(),
                reason: "Connection timeout must be > 0".to_string(),
            });
        }

        if config.view_distance < 2 || config.view_distance > 32 {
            return Err(ConfigError::InvalidValue {
                field: "minecraft.view_distance".to_string(),
                reason: "View distance must be between 2 and 32".to_string(),
            });
        }

        Ok(())
    }

    fn validate_agent(&self, config: &AgentConfig) -> Result<(), ConfigError> {
        if config.max_agents == 0 {
            return Err(ConfigError::InvalidValue {
                field: "agent.max_agents".to_string(),
                reason: "Max agents must be > 0".to_string(),
            });
        }

        if config.decision_loop_interval_ms == 0 {
            return Err(ConfigError::InvalidValue {
                field: "agent.decision_loop_interval_ms".to_string(),
                reason: "Decision loop interval must be > 0".to_string(),
            });
        }

        if config.perception_update_interval_ms == 0 {
            return Err(ConfigError::InvalidValue {
                field: "agent.perception_update_interval_ms".to_string(),
                reason: "Perception update interval must be > 0".to_string(),
            });
        }

        if !(0.0..=1.0).contains(&config.health_critical_threshold) {
            return Err(ConfigError::InvalidValue {
                field: "agent.health_critical_threshold".to_string(),
                reason: "Health critical threshold must be between 0.0 and 1.0".to_string(),
            });
        }

        if !(0.0..=1.0).contains(&config.hunger_critical_threshold) {
            return Err(ConfigError::InvalidValue {
                field: "agent.hunger_critical_threshold".to_string(),
                reason: "Hunger critical threshold must be between 0.0 and 1.0".to_string(),
            });
        }

        if config.max_reconnect_attempts > 100 {
            return Err(ConfigError::InvalidValue {
                field: "agent.max_reconnect_attempts".to_string(),
                reason: "Max reconnect attempts should not exceed 100".to_string(),
            });
        }

        Ok(())
    }

    fn validate_group(&self, config: &GroupConfig) -> Result<(), ConfigError> {
        if config.max_groups_per_swarm == 0 {
            return Err(ConfigError::InvalidValue {
                field: "group.max_groups_per_swarm".to_string(),
                reason: "Max groups per swarm must be > 0".to_string(),
            });
        }

        if config.max_agents_per_group == 0 {
            return Err(ConfigError::InvalidValue {
                field: "group.max_agents_per_group".to_string(),
                reason: "Max agents per group must be > 0".to_string(),
            });
        }

        if config.min_group_size > config.max_group_size {
            return Err(ConfigError::InvalidValue {
                field: "group.min_group_size".to_string(),
                reason: "Min group size cannot exceed max group size".to_string(),
            });
        }

        if config.max_agents_per_group < config.max_group_size {
            return Err(ConfigError::InvalidValue {
                field: "group.max_agents_per_group".to_string(),
                reason: "Max agents per group must be >= max group size".to_string(),
            });
        }

        if config.formation_timeout_secs == 0 {
            return Err(ConfigError::InvalidValue {
                field: "group.formation_timeout_secs".to_string(),
                reason: "Formation timeout must be > 0".to_string(),
            });
        }

        if config.help_request_timeout_secs == 0 {
            return Err(ConfigError::InvalidValue {
                field: "group.help_request_timeout_secs".to_string(),
                reason: "Help request timeout must be > 0".to_string(),
            });
        }

        if config.handoff_timeout_secs == 0 {
            return Err(ConfigError::InvalidValue {
                field: "group.handoff_timeout_secs".to_string(),
                reason: "Handoff timeout must be > 0".to_string(),
            });
        }

        Ok(())
    }

    fn validate_hive(&self, config: &HiveConfig) -> Result<(), ConfigError> {
        if config.max_swarms == 0 {
            return Err(ConfigError::InvalidValue {
                field: "hive.max_swarms".to_string(),
                reason: "Max swarms must be > 0".to_string(),
            });
        }

        if config.knowledge_validation_threshold < 0.0 || config.knowledge_validation_threshold > 1.0 {
            return Err(ConfigError::InvalidValue {
                field: "hive.knowledge_validation_threshold".to_string(),
                reason: "Knowledge validation threshold must be between 0.0 and 1.0".to_string(),
            });
        }

        if config.max_knowledge_entries == 0 {
            return Err(ConfigError::InvalidValue {
                field: "hive.max_knowledge_entries".to_string(),
                reason: "Max knowledge entries must be > 0".to_string(),
            });
        }

        Ok(())
    }

    fn validate_llm(&self, config: &LlmConfig) -> Result<(), ConfigError> {
        if !config.enabled {
            return Ok(());
        }

        if config.primary_provider.is_empty() {
            return Err(ConfigError::InvalidValue {
                field: "llm.primary_provider".to_string(),
                reason: "Primary provider must be specified when LLM is enabled".to_string(),
            });
        }

        if !config.providers.contains_key(&config.primary_provider) {
            return Err(ConfigError::InvalidValue {
                field: "llm.primary_provider".to_string(),
                reason: format!("Primary provider '{}' not found in providers", config.primary_provider),
            });
        }

        for fallback in &config.fallback_providers {
            if !config.providers.contains_key(fallback) {
                return Err(ConfigError::InvalidValue {
                    field: "llm.fallback_providers".to_string(),
                    reason: format!("Fallback provider '{}' not found in providers", fallback),
                });
            }
        }

        if config.request_timeout_secs == 0 {
            return Err(ConfigError::InvalidValue {
                field: "llm.request_timeout_secs".to_string(),
                reason: "Request timeout must be > 0".to_string(),
            });
        }

        if config.token_budget_per_minute == 0 {
            return Err(ConfigError::InvalidValue {
                field: "llm.token_budget_per_minute".to_string(),
                reason: "Token budget per minute must be > 0".to_string(),
            });
        }

        if !(0.0..=2.0).contains(&config.temperature) {
            return Err(ConfigError::InvalidValue {
                field: "llm.temperature".to_string(),
                reason: "Temperature must be between 0.0 and 2.0".to_string(),
            });
        }

        // Validate each provider
        for (name, provider) in &config.providers {
            self.validate_llm_provider(name, provider)?;
        }

        Ok(())
    }

    fn validate_llm_provider(&self, name: &str, provider: &LlmProviderConfig) -> Result<(), ConfigError> {
        if provider.endpoint.is_empty() {
            return Err(ConfigError::InvalidValue {
                field: format!("llm.providers.{}.endpoint", name),
                reason: "Provider endpoint cannot be empty".to_string(),
            });
        }

        if provider.model.is_empty() {
            return Err(ConfigError::InvalidValue {
                field: format!("llm.providers.{}.model", name),
                reason: "Provider model cannot be empty".to_string(),
            });
        }

        if provider.max_tokens == 0 {
            return Err(ConfigError::InvalidValue {
                field: format!("llm.providers.{}.max_tokens", name),
                reason: "Max tokens must be > 0".to_string(),
            });
        }

        if !(0.0..=2.0).contains(&provider.temperature) {
            return Err(ConfigError::InvalidValue {
                field: format!("llm.providers.{}.temperature", name),
                reason: "Temperature must be between 0.0 and 2.0".to_string(),
            });
        }

        if !(0.0..=1.0).contains(&provider.top_p) {
            return Err(ConfigError::InvalidValue {
                field: format!("llm.providers.{}.top_p", name),
                reason: "Top-p must be between 0.0 and 1.0".to_string(),
            });
        }

        if provider.timeout_secs == 0 {
            return Err(ConfigError::InvalidValue {
                field: format!("llm.providers.{}.timeout_secs", name),
                reason: "Timeout must be > 0".to_string(),
            });
        }

        Ok(())
    }

    fn validate_storage(&self, config: &StorageConfig) -> Result<(), ConfigError> {
        if config.connection_pool_size == 0 {
            return Err(ConfigError::InvalidValue {
                field: "storage.connection_pool_size".to_string(),
                reason: "Connection pool size must be > 0".to_string(),
            });
        }

        if config.backup_interval_hours == 0 {
            return Err(ConfigError::InvalidValue {
                field: "storage.backup_interval_hours".to_string(),
                reason: "Backup interval must be > 0".to_string(),
            });
        }

        if config.vacuum_interval_days == 0 {
            return Err(ConfigError::InvalidValue {
                field: "storage.vacuum_interval_days".to_string(),
                reason: "Vacuum interval must be > 0".to_string(),
            });
        }

        if matches!(config.database_type, DatabaseType::Postgres) {
            if config.postgres_url.is_none() || config.postgres_url.as_ref().unwrap().is_empty() {
                return Err(ConfigError::InvalidValue {
                    field: "storage.postgres_url".to_string(),
                    reason: "Postgres URL required when database type is Postgres".to_string(),
                });
            }
        }

        Ok(())
    }

    fn validate_safety(&self, config: &SafetyConfig) -> Result<(), ConfigError> {
        if config.max_distance_from_spawn.is_some_and(|d| d <= 0.0) {
            return Err(ConfigError::InvalidValue {
                field: "safety.max_distance_from_spawn".to_string(),
                reason: "Max distance from spawn must be > 0".to_string(),
            });
        }

        // Validate resource limits
        let limits = &config.resource_limits;
        if !(0.0..=100.0).contains(&limits.max_cpu_percent) {
            return Err(ConfigError::InvalidValue {
                field: "safety.resource_limits.max_cpu_percent".to_string(),
                reason: "Max CPU percent must be between 0 and 100".to_string(),
            });
        }

        if limits.max_memory_mb == 0 {
            return Err(ConfigError::InvalidValue {
                field: "safety.resource_limits.max_memory_mb".to_string(),
                reason: "Max memory must be > 0".to_string(),
            });
        }

        if limits.max_concurrent_operations == 0 {
            return Err(ConfigError::InvalidValue {
                field: "safety.resource_limits.max_concurrent_operations".to_string(),
                reason: "Max concurrent operations must be > 0".to_string(),
            });
        }

        // Check for conflicts between allowlist and denylist
        let allowlist: HashSet<_> = config.command_allowlist.iter().collect();
        let denylist: HashSet<_> = config.command_denylist.iter().collect();
        let intersection: Vec<_> = allowlist.intersection(&denylist).collect();
        if !intersection.is_empty() {
            return Err(ConfigError::Conflict {
                field: "safety.command_allowlist/denylist".to_string(),
                reason: format!("Commands appear in both allowlist and denylist: {:?}", intersection),
            });
        }

        Ok(())
    }

    fn validate_observability(&self, config: &ObservabilityConfig) -> Result<(), ConfigError> {
        // Validate logging
        let valid_levels = ["trace", "debug", "info", "warn", "error"];
        if !valid_levels.contains(&config.logging.level.to_lowercase().as_str()) {
            return Err(ConfigError::InvalidValue {
                field: "observability.logging.level".to_string(),
                reason: format!("Invalid log level: {}. Valid: {:?}", config.logging.level, valid_levels),
            });
        }

        // Validate metrics
        if config.metrics.interval_secs == 0 {
            return Err(ConfigError::InvalidValue {
                field: "observability.metrics.interval_secs".to_string(),
                reason: "Metrics interval must be > 0".to_string(),
            });
        }

        // Validate tracing
        if !(0.0..=1.0).contains(&config.tracing.sample_rate) {
            return Err(ConfigError::InvalidValue {
                field: "observability.tracing.sample_rate".to_string(),
                reason: "Sample rate must be between 0.0 and 1.0".to_string(),
            });
        }

        Ok(())
    }

    fn validate_runtime(&self, config: &RuntimeConfig) -> Result<(), ConfigError> {
        if config.worker_threads == 0 {
            return Err(ConfigError::InvalidValue {
                field: "runtime.worker_threads".to_string(),
                reason: "Worker threads must be > 0".to_string(),
            });
        }

        if config.max_blocking_threads == 0 {
            return Err(ConfigError::InvalidValue {
                field: "runtime.max_blocking_threads".to_string(),
                reason: "Max blocking threads must be > 0".to_string(),
            });
        }

        if config.gc_interval_secs == 0 {
            return Err(ConfigError::InvalidValue {
                field: "runtime.gc_interval_secs".to_string(),
                reason: "GC interval must be > 0".to_string(),
            });
        }

        Ok(())
    }

    fn validate_networking(&self, config: &NetworkingConfig) -> Result<(), ConfigError> {
        if config.port == 0 {
            return Err(ConfigError::InvalidValue {
                field: "networking.port".to_string(),
                reason: "Port must be > 0".to_string(),
            });
        }

        if config.max_connections == 0 {
            return Err(ConfigError::InvalidValue {
                field: "networking.max_connections".to_string(),
                reason: "Max connections must be > 0".to_string(),
            });
        }

        if config.request_timeout_secs == 0 {
            return Err(ConfigError::InvalidValue {
                field: "networking.request_timeout_secs".to_string(),
                reason: "Request timeout must be > 0".to_string(),
            });
        }

        if config.idle_timeout_secs == 0 {
            return Err(ConfigError::InvalidValue {
                field: "networking.idle_timeout_secs".to_string(),
                reason: "Idle timeout must be > 0".to_string(),
            });
        }

        if config.max_request_size_mb == 0 {
            return Err(ConfigError::InvalidValue {
                field: "networking.max_request_size_mb".to_string(),
                reason: "Max request size must be > 0".to_string(),
            });
        }

        if config.tls_enabled {
            if config.tls_cert_path.is_none() || config.tls_key_path.is_none() {
                return Err(ConfigError::InvalidValue {
                    field: "networking.tls_cert_path/tls_key_path".to_string(),
                    reason: "TLS cert and key paths required when TLS is enabled".to_string(),
                });
            }
        }

        Ok(())
    }

    fn validate_cross_references(&self, config: &SenaConfig) -> Result<(), ConfigError> {
        // Agent max_agents should be compatible with group settings
        let max_total_agents = config.group.max_groups_per_swarm * config.group.max_agents_per_group * config.hive.max_swarms;
        if config.agent.max_agents > max_total_agents {
            return Err(ConfigError::InvalidValue {
                field: "agent.max_agents".to_string(),
                reason: format!("Max agents ({}) exceeds theoretical maximum from group/hive settings ({})",
                    config.agent.max_agents, max_total_agents),
            });
        }

        // LLM token budget should be reasonable
        if config.llm.enabled {
            let max_possible_tokens = config.agent.max_agents as u32 * config.llm.max_tokens_per_request;
            if config.llm.token_budget_per_minute > max_possible_tokens * 10 {
                return Err(ConfigError::InvalidValue {
                    field: "llm.token_budget_per_minute".to_string(),
                    reason: "Token budget seems excessively high for the number of agents".to_string(),
                });
            }
        }

        Ok(())
    }
}

impl Default for ConfigValidator {
    fn default() -> Self {
        Self::new()
    }
}