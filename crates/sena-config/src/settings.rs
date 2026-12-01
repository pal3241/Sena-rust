//! Configuration settings for Sena.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use serde::{Deserialize, Serialize};
use sena_core::identity::*;

/// Root configuration for Sena.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SenaConfig {
    pub minecraft: MinecraftConfig,
    pub agent: AgentConfig,
    pub group: GroupConfig,
    pub hive: HiveConfig,
    pub llm: LlmConfig,
    pub storage: StorageConfig,
    pub safety: SafetyConfig,
    pub observability: ObservabilityConfig,
    pub runtime: RuntimeConfig,
    pub networking: NetworkingConfig,
}

impl Default for SenaConfig {
    fn default() -> Self {
        Self {
            minecraft: MinecraftConfig::default(),
            agent: AgentConfig::default(),
            group: GroupConfig::default(),
            hive: HiveConfig::default(),
            llm: LlmConfig::default(),
            storage: StorageConfig::default(),
            safety: SafetyConfig::default(),
            observability: ObservabilityConfig::default(),
            runtime: RuntimeConfig::default(),
            networking: NetworkingConfig::default(),
        }
    }
}

/// Minecraft connection configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftConfig {
    pub server_address: String,
    pub server_port: u16,
    pub username: String,
    pub auth_type: AuthType,
    pub auth_token: Option<String>,
    pub version: Option<String>,
    pub protocol_version: Option<i32>,
    pub connection_timeout_secs: u64,
    pub keepalive_interval_secs: u64,
    pub compression_threshold: usize,
    pub view_distance: i32,
    pub simulation_distance: i32,
    pub enable_compression: bool,
    pub enable_encryption: bool,
    pub proxy: Option<ProxyConfig>,
}

impl Default for MinecraftConfig {
    fn default() -> Self {
        Self {
            server_address: "localhost".to_string(),
            server_port: 25565,
            username: "SenaBot".to_string(),
            auth_type: AuthType::Offline,
            auth_token: None,
            version: None,
            protocol_version: None,
            connection_timeout_secs: 30,
            keepalive_interval_secs: 20,
            compression_threshold: 256,
            view_distance: 10,
            simulation_distance: 5,
            enable_compression: true,
            enable_encryption: true,
            proxy: None,
        }
    }
}

/// Authentication type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuthType {
    Offline,
    Microsoft,
    Mojang,
    Custom,
}

/// Proxy configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyConfig {
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub proxy_type: ProxyType,
}

/// Proxy type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProxyType {
    Http,
    Socks4,
    Socks5,
}

/// Agent runtime configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub max_agents: usize,
    pub default_capabilities: Vec<String>,
    pub decision_loop_interval_ms: u64,
    pub perception_update_interval_ms: u64,
    pub experience_batch_size: usize,
    pub experience_flush_interval_ms: u64,
    pub local_knowledge_cache_size: usize,
    pub max_concurrent_tasks: usize,
    pub task_timeout_default_ms: u64,
    pub health_critical_threshold: f32,
    pub hunger_critical_threshold: f32,
    pub auto_reconnect: bool,
    pub max_reconnect_attempts: u32,
    pub reconnect_delay_ms: u64,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            max_agents: 10,
            default_capabilities: vec![
                "Walk".to_string(),
                "Sprint".to_string(),
                "Swim".to_string(),
                "Pathfind".to_string(),
                "MineStone".to_string(),
                "ChopWood".to_string(),
                "DigDirt".to_string(),
                "DigSand".to_string(),
                "GatherPlants".to_string(),
                "ManageHunger".to_string(),
                "ManageHealth".to_string(),
                "CraftTools".to_string(),
                "ManageInventory".to_string(),
                "CommunicateChat".to_string(),
            ],
            decision_loop_interval_ms: 100,
            perception_update_interval_ms: 50,
            experience_batch_size: 100,
            experience_flush_interval_ms: 5000,
            local_knowledge_cache_size: 1000,
            max_concurrent_tasks: 3,
            task_timeout_default_ms: 300_000,
            health_critical_threshold: 0.3,
            hunger_critical_threshold: 0.3,
            auto_reconnect: true,
            max_reconnect_attempts: 10,
            reconnect_delay_ms: 5000,
        }
    }
}

/// Group coordination configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupConfig {
    pub max_groups_per_swarm: usize,
    pub max_agents_per_group: usize,
    pub formation_timeout_secs: u64,
    pub task_assignment_strategy: TaskAssignmentStrategy,
    pub help_request_timeout_secs: u64,
    pub handoff_timeout_secs: u64,
    pub resource_reservation_timeout_secs: u64,
    pub group_memory_retention_days: u32,
    pub performance_evaluation_interval_secs: u64,
    pub min_group_size: usize,
    pub max_group_size: usize,
}

impl Default for GroupConfig {
    fn default() -> Self {
        Self {
            max_groups_per_swarm: 5,
            max_agents_per_group: 8,
            formation_timeout_secs: 30,
            task_assignment_strategy: TaskAssignmentStrategy::CapabilityBased,
            help_request_timeout_secs: 60,
            handoff_timeout_secs: 30,
            resource_reservation_timeout_secs: 120,
            group_memory_retention_days: 30,
            performance_evaluation_interval_secs: 300,
            min_group_size: 2,
            max_group_size: 8,
        }
    }
}

/// Task assignment strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskAssignmentStrategy {
    CapabilityBased,
    DistanceBased,
    LoadBalanced,
    RoundRobin,
    PriorityBased,
    Hybrid,
}

/// Hive coordination configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HiveConfig {
    pub max_swarms: usize,
    pub global_objective_timeout_secs: u64,
    pub knowledge_sync_interval_secs: u64,
    pub strategy_evaluation_interval_secs: u64,
    pub global_memory_retention_days: u32,
    pub max_knowledge_entries: usize,
    pub knowledge_validation_threshold: f32,
    pub auto_promote_knowledge: bool,
    pub cross_swarm_coordination: bool,
}

impl Default for HiveConfig {
    fn default() -> Self {
        Self {
            max_swarms: 10,
            global_objective_timeout_secs: 3600,
            knowledge_sync_interval_secs: 60,
            strategy_evaluation_interval_secs: 600,
            global_memory_retention_days: 90,
            max_knowledge_entries: 10000,
            knowledge_validation_threshold: 0.7,
            auto_promote_knowledge: false,
            cross_swarm_coordination: true,
        }
    }
}

/// LLM provider configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    pub enabled: bool,
    pub primary_provider: String,
    pub fallback_providers: Vec<String>,
    pub providers: HashMap<String, LlmProviderConfig>,
    pub request_timeout_secs: u64,
    pub max_retries: u32,
    pub retry_delay_ms: u64,
    pub circuit_breaker_threshold: u32,
    pub circuit_breaker_timeout_secs: u64,
    pub token_budget_per_minute: u32,
    pub max_tokens_per_request: u32,
    pub temperature: f32,
    pub structured_output: bool,
    pub planning_max_steps: usize,
    pub planning_timeout_secs: u64,
}

impl Default for LlmConfig {
    fn default() -> Self {
        let mut providers = HashMap::new();
        providers.insert("ollama".to_string(), LlmProviderConfig::ollama_default());
        providers.insert("openai".to_string(), LlmProviderConfig::openai_default());

        Self {
            enabled: false,
            primary_provider: "ollama".to_string(),
            fallback_providers: vec!["openai".to_string()],
            providers,
            request_timeout_secs: 30,
            max_retries: 2,
            retry_delay_ms: 1000,
            circuit_breaker_threshold: 5,
            circuit_breaker_timeout_secs: 60,
            token_budget_per_minute: 100000,
            max_tokens_per_request: 4096,
            temperature: 0.3,
            structured_output: true,
            planning_max_steps: 20,
            planning_timeout_secs: 60,
        }
    }
}

/// Individual LLM provider configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmProviderConfig {
    pub provider_type: LlmProviderType,
    pub endpoint: String,
    pub api_key: Option<String>,
    pub model: String,
    pub max_tokens: u32,
    pub temperature: f32,
    pub top_p: f32,
    pub frequency_penalty: f32,
    pub presence_penalty: f32,
    pub timeout_secs: u64,
    pub rate_limit_rpm: u32,
    pub rate_limit_tpm: u32,
    pub extra_headers: HashMap<String, String>,
    pub extra_params: HashMap<String, serde_json::Value>,
}

impl LlmProviderConfig {
    pub fn ollama_default() -> Self {
        Self {
            provider_type: LlmProviderType::Ollama,
            endpoint: "http://localhost:11434".to_string(),
            api_key: None,
            model: "llama3".to_string(),
            max_tokens: 4096,
            temperature: 0.3,
            top_p: 0.9,
            frequency_penalty: 0.0,
            presence_penalty: 0.0,
            timeout_secs: 30,
            rate_limit_rpm: 60,
            rate_limit_tpm: 100000,
            extra_headers: HashMap::new(),
            extra_params: HashMap::new(),
        }
    }

    pub fn openai_default() -> Self {
        Self {
            provider_type: LlmProviderType::OpenAI,
            endpoint: "https://api.openai.com/v1".to_string(),
            api_key: None,
            model: "gpt-4-turbo".to_string(),
            max_tokens: 4096,
            temperature: 0.3,
            top_p: 1.0,
            frequency_penalty: 0.0,
            presence_penalty: 0.0,
            timeout_secs: 60,
            rate_limit_rpm: 60,
            rate_limit_tpm: 100000,
            extra_headers: HashMap::new(),
            extra_params: HashMap::new(),
        }
    }
}

/// LLM provider type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LlmProviderType {
    Ollama,
    OpenAI,
    Anthropic,
    NvidiaNim,
    Custom,
}

/// Storage configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    pub database_type: DatabaseType,
    pub sqlite_path: PathBuf,
    pub postgres_url: Option<String>,
    pub redis_url: Option<String>,
    pub connection_pool_size: u32,
    pub migration_enabled: bool,
    pub backup_enabled: bool,
    pub backup_interval_hours: u32,
    pub backup_retention_days: u32,
    pub wal_enabled: bool,
    pub vacuum_interval_days: u32,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            database_type: DatabaseType::Sqlite,
            sqlite_path: PathBuf::from("./data/sena.db"),
            postgres_url: None,
            redis_url: None,
            connection_pool_size: 10,
            migration_enabled: true,
            backup_enabled: true,
            backup_interval_hours: 24,
            backup_retention_days: 30,
            wal_enabled: true,
            vacuum_interval_days: 7,
        }
    }
}

/// Database type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseType {
    Sqlite,
    Postgres,
    Redb,
}

/// Safety configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyConfig {
    pub enabled: bool,
    pub max_action_risk: RiskLevel,
    pub require_approval_for: Vec<String>,
    pub blocked_actions: Vec<String>,
    pub blocked_items: Vec<String>,
    pub blocked_locations: Vec<BlockedLocation>,
    pub max_distance_from_spawn: Option<f64>,
    pub pvp_allowed: bool,
    pub griefing_prevention: bool,
    pub chat_filter_enabled: bool,
    pub chat_filter_words: Vec<String>,
    pub command_allowlist: Vec<String>,
    pub command_denylist: Vec<String>,
    pub resource_limits: ResourceLimits,
    pub emergency_stop_key: Option<String>,
}

impl Default for SafetyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_action_risk: RiskLevel::Moderate,
            require_approval_for: vec![
                "attack_player".to_string(),
                "break_bedrock".to_string(),
                "use_command_block".to_string(),
                "modify_spawner".to_string(),
            ],
            blocked_actions: vec![],
            blocked_items: vec![],
            blocked_locations: vec![],
            max_distance_from_spawn: Some(10000.0),
            pvp_allowed: false,
            griefing_prevention: true,
            chat_filter_enabled: true,
            chat_filter_words: vec![],
            command_allowlist: vec![],
            command_denylist: vec!["op", "deop", "ban", "pardon", "kick", "stop", "restart"],
            resource_limits: ResourceLimits::default(),
            emergency_stop_key: Some("ESCAPE".to_string()),
        }
    }
}

/// Risk level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RiskLevel {
    None = 0,
    Low = 1,
    Moderate = 2,
    High = 3,
    Critical = 4,
}

/// Blocked location.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockedLocation {
    pub dimension: String,
    pub min_x: f64,
    pub max_x: f64,
    pub min_y: f64,
    pub max_y: f64,
    pub min_z: f64,
    pub max_z: f64,
    pub reason: String,
}

/// Resource limits.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceLimits {
    pub max_cpu_percent: f32,
    pub max_memory_mb: u64,
    pub max_disk_mb: u64,
    pub max_network_mbps: f32,
    pub max_llm_tokens_per_minute: u32,
    pub max_concurrent_operations: usize,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_cpu_percent: 80.0,
            max_memory_mb: 2048,
            max_disk_mb: 10240,
            max_network_mbps: 100.0,
            max_llm_tokens_per_minute: 100000,
            max_concurrent_operations: 50,
        }
    }
}

/// Observability configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservabilityConfig {
    pub logging: LoggingConfig,
    pub metrics: MetricsConfig,
    pub tracing: TracingConfig,
    pub diagnostics: DiagnosticsConfig,
}

impl Default for ObservabilityConfig {
    fn default() -> Self {
        Self {
            logging: LoggingConfig::default(),
            metrics: MetricsConfig::default(),
            tracing: TracingConfig::default(),
            diagnostics: DiagnosticsConfig::default(),
        }
    }
}

/// Logging configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub format: LogFormat,
    pub output: LogOutput,
    pub file_path: Option<PathBuf>,
    pub max_file_size_mb: u64,
    pub max_files: u32,
    pub include_timestamp: bool,
    pub include_thread: bool,
    pub include_location: bool,
    pub color: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            format: LogFormat::Json,
            output: LogOutput::Stdout,
            file_path: Some(PathBuf::from("./logs/sena.log")),
            max_file_size_mb: 100,
            max_files: 10,
            include_timestamp: true,
            include_thread: true,
            include_location: true,
            color: false,
        }
    }
}

/// Log format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    Json,
    Text,
    Compact,
}

/// Log output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogOutput {
    Stdout,
    Stderr,
    File,
    Both,
}

/// Metrics configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    pub enabled: bool,
    pub endpoint: String,
    pub interval_secs: u64,
    pub prefix: String,
    pub buckets: Vec<f64>,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            endpoint: "0.0.0.0:9090".to_string(),
            interval_secs: 10,
            prefix: "sena".to_string(),
            buckets: vec![
                0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
            ],
        }
    }
}

/// Tracing configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracingConfig {
    pub enabled: bool,
    pub endpoint: Option<String>,
    pub sample_rate: f32,
    pub max_spans_per_trace: usize,
    pub export_timeout_secs: u64,
}

impl Default for TracingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            endpoint: None,
            sample_rate: 0.1,
            max_spans_per_trace: 1000,
            export_timeout_secs: 10,
        }
    }
}

/// Diagnostics configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticsConfig {
    pub enabled: bool,
    pub health_check_interval_secs: u64,
    pub debug_endpoint: Option<String>,
    pub profile_enabled: bool,
    pub memory_profiling: bool,
    pub cpu_profiling: bool,
}

impl Default for DiagnosticsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            health_check_interval_secs: 30,
            debug_endpoint: Some("0.0.0.0:9091".to_string()),
            profile_enabled: false,
            memory_profiling: false,
            cpu_profiling: false,
        }
    }
}

/// Runtime configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeConfig {
    pub worker_threads: usize,
    pub max_blocking_threads: usize,
    pub thread_stack_size: Option<usize>,
    pub enable_metrics: bool,
    pub enable_tracing: bool,
    pub gc_interval_secs: u64,
    pub memory_limit_mb: Option<u64>,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            worker_threads: num_cpus::get(),
            max_blocking_threads: 512,
            thread_stack_size: None,
            enable_metrics: true,
            enable_tracing: true,
            gc_interval_secs: 60,
            memory_limit_mb: None,
        }
    }
}

/// Networking configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkingConfig {
    pub bind_address: String,
    pub port: u16,
    pub tls_enabled: bool,
    pub tls_cert_path: Option<PathBuf>,
    pub tls_key_path: Option<PathBuf>,
    pub max_connections: usize,
    pub request_timeout_secs: u64,
    pub idle_timeout_secs: u64,
    pub max_request_size_mb: usize,
    pub enable_websocket: bool,
    pub websocket_path: String,
}

impl Default for NetworkingConfig {
    fn default() -> Self {
        Self {
            bind_address: "0.0.0.0".to_string(),
            port: 8080,
            tls_enabled: false,
            tls_cert_path: None,
            tls_key_path: None,
            max_connections: 1000,
            request_timeout_secs: 30,
            idle_timeout_secs: 60,
            max_request_size_mb: 10,
            enable_websocket: true,
            websocket_path: "/ws".to_string(),
        }
    }
}