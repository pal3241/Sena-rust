//! Configuration sections and defaults.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SenaConfig {
    pub minecraft: MinecraftConfig,
    pub agent: AgentConfig,
    pub safety: SafetyConfig,
    pub storage: StorageConfig,
    pub observability: ObservabilityConfig,
    pub ai: AiConfig,
}

impl Default for SenaConfig {
    fn default() -> Self {
        Self {
            minecraft: MinecraftConfig::default(),
            agent: AgentConfig::default(),
            safety: SafetyConfig::default(),
            storage: StorageConfig::default(),
            observability: ObservabilityConfig::default(),
            ai: AiConfig::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MinecraftConfig {
    pub server_address: String,
    pub username: String,
    pub auth_type: String,
    pub view_distance: i32,
    pub simulation_distance: i32,
    pub connection_timeout_ms: u64,
}

impl Default for MinecraftConfig {
    fn default() -> Self {
        Self {
            server_address: "localhost:25565".to_string(),
            username: "SenaBot".to_string(),
            auth_type: "offline".to_string(),
            view_distance: 10,
            simulation_distance: 5,
            connection_timeout_ms: 30_000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentConfig {
    pub max_agents: usize,
    pub tick_interval_ms: u64,
    pub action_timeout_ms: u64,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            max_agents: 8,
            tick_interval_ms: 50,
            action_timeout_ms: 30_000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SafetyConfig {
    pub enabled: bool,
    pub require_approval_for_high_risk: bool,
    pub max_risk_without_approval: String,
}

impl Default for SafetyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            require_approval_for_high_risk: true,
            max_risk_without_approval: "low".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StorageConfig {
    pub database_url: String,
    pub backup_dir: String,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            database_url: "sqlite://sena.db".to_string(),
            backup_dir: "backups".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObservabilityConfig {
    pub level: String,
    pub json: bool,
}

impl Default for ObservabilityConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            json: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AiConfig {
    pub enabled: bool,
    pub provider: String,
    pub model: String,
    pub timeout_ms: u64,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "none".to_string(),
            model: String::new(),
            timeout_ms: 30_000,
        }
    }
}
