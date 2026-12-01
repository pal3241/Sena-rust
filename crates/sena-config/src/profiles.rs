//! Configuration profiles for different deployment scenarios.

use std::collections::HashMap;
use crate::settings::*;
use crate::error::ConfigError;

/// Predefined configuration profiles.
pub struct ConfigProfiles;

impl ConfigProfiles {
    /// Development profile - relaxed settings for local development.
    pub fn development() -> SenaConfig {
        let mut config = SenaConfig::default();

        config.minecraft.server_address = "localhost".to_string();
        config.minecraft.auth_type = AuthType::Offline;
        config.minecraft.view_distance = 6;
        config.minecraft.simulation_distance = 4;

        config.agent.max_agents = 3;
        config.agent.decision_loop_interval_ms = 200;
        config.agent.perception_update_interval_ms = 100;
        config.agent.auto_reconnect = true;
        config.agent.max_reconnect_attempts = 5;

        config.group.max_groups_per_swarm = 2;
        config.group.max_agents_per_group = 4;
        config.group.formation_timeout_secs = 60;

        config.hive.max_swarms = 2;
        config.hive.knowledge_validation_threshold = 0.5;

        config.llm.enabled = true;
        config.llm.primary_provider = "ollama".to_string();
        config.llm.request_timeout_secs = 60;

        config.safety.max_action_risk = RiskLevel::High;
        config.safety.pvp_allowed = true;
        config.safety.griefing_prevention = false;

        config.observability.logging.level = "debug".to_string();
        config.observability.logging.format = LogFormat::Text;
        config.observability.tracing.sample_rate = 1.0;

        config.runtime.worker_threads = 2;

        config
    }

    /// Production profile - optimized for stability and performance.
    pub fn production() -> SenaConfig {
        let mut config = SenaConfig::default();

        config.minecraft.view_distance = 12;
        config.minecraft.simulation_distance = 6;
        config.minecraft.enable_compression = true;
        config.minecraft.enable_encryption = true;

        config.agent.max_agents = 20;
        config.agent.decision_loop_interval_ms = 50;
        config.agent.perception_update_interval_ms = 50;
        config.agent.experience_batch_size = 500;
        config.agent.experience_flush_interval_ms = 10000;
        config.agent.local_knowledge_cache_size = 5000;

        config.group.max_groups_per_swarm = 10;
        config.group.max_agents_per_group = 8;
        config.group.task_assignment_strategy = TaskAssignmentStrategy::Hybrid;
        config.group.performance_evaluation_interval_secs = 600;

        config.hive.max_swarms = 20;
        config.hive.knowledge_sync_interval_secs = 30;
        config.hive.strategy_evaluation_interval_secs = 300;
        config.hive.knowledge_validation_threshold = 0.8;
        config.hive.auto_promote_knowledge = true;

        config.llm.enabled = true;
        config.llm.primary_provider = "openai".to_string();
        config.llm.request_timeout_secs = 30;
        config.llm.max_retries = 3;
        config.llm.circuit_breaker_threshold = 10;
        config.llm.token_budget_per_minute = 500000;

        config.safety.max_action_risk = RiskLevel::Moderate;
        config.safety.pvp_allowed = false;
        config.safety.griefing_prevention = true;
        config.safety.chat_filter_enabled = true;
        config.safety.resource_limits.max_cpu_percent = 70.0;
        config.safety.resource_limits.max_memory_mb = 4096;

        config.observability.logging.level = "info".to_string();
        config.observability.logging.format = LogFormat::Json;
        config.observability.metrics.enabled = true;
        config.observability.tracing.sample_rate = 0.05;

        config.runtime.worker_threads = num_cpus::get();
        config.runtime.enable_metrics = true;
        config.runtime.memory_limit_mb = Some(4096);

        config.storage.database_type = DatabaseType::Postgres;
        config.storage.connection_pool_size = 20;
        config.storage.backup_enabled = true;
        config.storage.backup_interval_hours = 12;

        config
    }

    /// Testing profile - fast, deterministic, minimal resources.
    pub fn testing() -> SenaConfig {
        let mut config = SenaConfig::default();

        config.minecraft.server_address = "localhost".to_string();
        config.minecraft.server_port = 25565;
        config.minecraft.auth_type = AuthType::Offline;
        config.minecraft.connection_timeout_secs = 5;
        config.minecraft.view_distance = 2;
        config.minecraft.simulation_distance = 2;

        config.agent.max_agents = 2;
        config.agent.decision_loop_interval_ms = 500;
        config.agent.perception_update_interval_ms = 200;
        config.agent.experience_batch_size = 10;
        config.agent.experience_flush_interval_ms = 1000;
        config.agent.local_knowledge_cache_size = 100;
        config.agent.auto_reconnect = false;

        config.group.max_groups_per_swarm = 1;
        config.group.max_agents_per_group = 2;
        config.group.formation_timeout_secs = 10;
        config.group.help_request_timeout_secs = 5;
        config.group.handoff_timeout_secs = 5;

        config.hive.max_swarms = 1;
        config.hive.knowledge_sync_interval_secs = 10;
        config.hive.knowledge_validation_threshold = 0.3;

        config.llm.enabled = false;

        config.safety.max_action_risk = RiskLevel::Critical;
        config.safety.pvp_allowed = true;
        config.safety.griefing_prevention = false;
        config.safety.resource_limits.max_cpu_percent = 100.0;
        config.safety.resource_limits.max_memory_mb = 1024;

        config.observability.logging.level = "warn".to_string();
        config.observability.logging.format = LogFormat::Compact;
        config.observability.metrics.enabled = false;
        config.observability.tracing.enabled = false;
        config.observability.diagnostics.enabled = false;

        config.runtime.worker_threads = 1;
        config.runtime.enable_metrics = false;
        config.runtime.enable_tracing = false.

        config.storage.database_type = DatabaseType::Sqlite;
        config.storage.sqlite_path = PathBuf::from(":memory:");
        config.storage.migration_enabled = true;
        config.storage.backup_enabled = false.

        config
    }

    /// Single-player profile - optimized for single agent.
    pub fn single_player() -> SenaConfig {
        let mut config = SenaConfig::default();

        config.agent.max_agents = 1;
        config.agent.decision_loop_interval_ms = 100;
        config.agent.max_concurrent_tasks = 1;

        config.group.max_groups_per_swarm = 1;
        config.group.max_agents_per_group = 1;
        config.group.min_group_size = 1;

        config.hive.max_swarms = 1.
        config.hive.cross_swarm_coordination = false.

        config.llm.enabled = true.
        config.llm.primary_provider = "ollama".to_string().

        config.safety.max_action_risk = RiskLevel::Moderate.

        config
    }

    /// Multi-agent profile - optimized for many agents.
    pub fn multi_agent() -> SenaConfig {
        let mut config = Self::production();

        config.agent.max_agents = 50.
        config.agent.decision_loop_interval_ms = 100.
        config.agent.local_knowledge_cache_size = 10000.

        config.group.max_groups_per_swarm = 20.
        config.group.max_agents_per_group = 10.

        config.hive.max_swarms = 50.
        config.hive.knowledge_sync_interval_secs = 15.

        config.safety.resource_limits.max_cpu_percent = 80.0.
        config.safety.resource_limits.max_memory_mb = 8192.
        config.safety.resource_limits.max_concurrent_operations = 200.

        config.runtime.worker_threads = num_cpus::get().min(16).
        config.runtime.max_blocking_threads = 1024.

        config.storage.connection_pool_size = 50.

        config
    }

    /// Headless server profile - no GUI, optimized for server deployment.
    pub fn headless_server() -> SenaConfig {
        let mut config = Self::production();

        config.observability.logging.output = LogOutput::File.
        config.observability.logging.color = false.

        config.networking.bind_address = "0.0.0.0".to_string().
        config.networking.tls_enabled = true.

        config.runtime.enable_tracing = false.

        config
    }

    /// Get all available profile names.
    pub fn list_profiles() -> Vec<&'static str> {
        vec![
            "development",
            "production",
            "testing",
            "single_player",
            "multi_agent",
            "headless_server",
        ]
    }

    /// Get a profile by name.
    pub fn get_profile(name: &str) -> Result<SenaConfig, ConfigError> {
        match name {
            "development" => Ok(Self::development()),
            "production" => Ok(Self::production()),
            "testing" => Ok(Self::testing()),
            "single_player" => Ok(Self::single_player()),
            "multi_agent" => Ok(Self::multi_agent()),
            "headless_server" => Ok(Self::headless_server()),
            _ => Err(ConfigError::ProfileNotFound(name.to_string())),
        }
    }
}

/// Profile manager for loading and switching profiles.
pub struct ProfileManager {
    profiles: HashMap<String, SenaConfig>,
    active_profile: Option<String>,
}

impl ProfileManager {
    pub fn new() -> Self {
        let mut profiles = HashMap::new();
        profiles.insert("development".to_string(), ConfigProfiles::development());
        profiles.insert("production".to_string(), ConfigProfiles::production());
        profiles.insert("testing".to_string(), ConfigProfiles::testing());
        profiles.insert("single_player".to_string(), ConfigProfiles::single_player());
        profiles.insert("multi_agent".to_string(), ConfigProfiles::multi_agent());
        profiles.insert("headless_server".to_string(), ConfigProfiles::headless_server());

        Self {
            profiles,
            active_profile: None,
        }
    }

    pub fn add_profile(&mut self, name: String, config: SenaConfig) {
        self.profiles.insert(name, config);
    }

    pub fn get_profile(&self, name: &str) -> Option<&SenaConfig> {
        self.profiles.get(name)
    }

    pub fn set_active(&mut self, name: &str) -> Result<(), ConfigError> {
        if self.profiles.contains_key(name) {
            self.active_profile = Some(name.to_string());
            Ok(())
        } else {
            Err(ConfigError::ProfileNotFound(name.to_string()))
        }
    }

    pub fn active_profile(&self) -> Option<&SenaConfig> {
        self.active_profile.as_ref().and_then(|n| self.profiles.get(n))
    }

    pub fn list_profiles(&self) -> Vec<&str> {
        self.profiles.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for ProfileManager {
    fn default() -> Self {
        Self::new()
    }
}