//! Diagnostics and health checking.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use crate::settings::DiagnosticsConfig;
use crate::error::ObservabilityError;
use sena_core::identity::*;

/// Health status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Unknown,
}

/// Component health.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentHealth {
    pub name: String,
    pub status: HealthStatus,
    pub message: Option<String>,
    pub last_check: chrono::DateTime<chrono::Utc>,
    pub metrics: HashMap<String, serde_json::Value>,
}

/// System health report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemHealthReport {
    pub overall_status: HealthStatus,
    pub components: Vec<ComponentHealth>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub uptime: Duration,
    pub version: String,
}

/// Diagnostics collector.
pub struct DiagnosticsCollector {
    config: DiagnosticsConfig,
    start_time: Instant,
    components: RwLock<HashMap<String, ComponentHealth>>,
    checks: RwLock<Vec<Box<dyn HealthCheck + Send + Sync>>>,
}

impl DiagnosticsCollector {
    pub fn new(config: DiagnosticsConfig) -> Self {
        Self {
            config,
            start_time: Instant::now(),
            components: RwLock::new(HashMap::new()),
            checks: RwLock::new(Vec::new()),
        }
    }

    /// Register a health check.
    pub fn register_check(&self, check: Box<dyn HealthCheck + Send + Sync>) {
        self.checks.write().push(check);
    }

    /// Register a component for health tracking.
    pub fn register_component(&self, name: impl Into<String>) {
        let name = name.into();
        self.components.write().insert(name.clone(), ComponentHealth {
            name: name.clone(),
            status: HealthStatus::Unknown,
            message: None,
            last_check: chrono::Utc::now(),
            metrics: HashMap::new(),
        });
    }

    /// Update component health.
    pub fn update_component(&self, name: &str, status: HealthStatus, message: Option<String>) {
        if let Some(component) = self.components.write().get_mut(name) {
            component.status = status;
            component.message = message;
            component.last_check = chrono::Utc::now();
        }
    }

    /// Add metric to component.
    pub fn add_component_metric(&self, name: &str, key: impl Into<String>, value: serde_json::Value) {
        if let Some(component) = self.components.write().get_mut(name) {
            component.metrics.insert(key.into(), value);
        }
    }

    /// Run all health checks.
    pub fn run_checks(&self) -> SystemHealthReport {
        let mut overall = HealthStatus::Healthy;
        let mut components = Vec::new();

        for check in self.checks.read().iter() {
            let result = check.check();
            match result.status {
                HealthStatus::Unhealthy => overall = HealthStatus::Unhealthy,
                HealthStatus::Degraded if overall != HealthStatus::Unhealthy => overall = HealthStatus::Degraded,
                _ => {}
            }
            components.push(result);
        }

        // Include registered components
        for component in self.components.read().values() {
            components.push(component.clone());
        }

        SystemHealthReport {
            overall_status: overall,
            components,
            timestamp: chrono::Utc::now(),
            uptime: self.start_time.elapsed(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    /// Get current health report without running checks.
    pub fn current_report(&self) -> SystemHealthReport {
        let components: Vec<ComponentHealth> = self.components.read().values().cloned().collect();
        let overall = if components.iter().any(|c| c.status == HealthStatus::Unhealthy) {
            HealthStatus::Unhealthy
        } else if components.iter().any(|c| c.status == HealthStatus::Degraded) {
            HealthStatus::Degraded
        } else if components.iter().any(|c| c.status == HealthStatus::Healthy) {
            HealthStatus::Healthy
        } else {
            HealthStatus::Unknown
        };

        SystemHealthReport {
            overall_status: overall,
            components,
            timestamp: chrono::Utc::now(),
            uptime: self.start_time.elapsed(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    /// Get component health.
    pub fn component_health(&self, name: &str) -> Option<ComponentHealth> {
        self.components.read().get(name).cloned()
    }
}

/// Health check trait.
pub trait HealthCheck: Send + Sync {
    fn name(&self) -> &str;
    fn check(&self) -> ComponentHealth;
}

/// Built-in health checks.
pub mod checks {
    use super::*;
    use std::sync::Arc;
    use tokio::sync::RwLock as AsyncRwLock;

    /// Check memory usage.
    pub struct MemoryCheck {
        pub max_mb: u64,
    }

    impl HealthCheck for MemoryCheck {
        fn name(&self) -> &str {
            "memory"
        }

        fn check(&self) -> ComponentHealth {
            let mut sys = sysinfo::System::new_all();
            sys.refresh_memory();
            let used_mb = sys.used_memory() / 1024 / 1024;
            let total_mb = sys.total_memory() / 1024 / 1024;
            let percent = (used_mb as f64 / total_mb as f64 * 100.0) as u64;

            let status = if used_mb > self.max_mb {
                HealthStatus::Unhealthy
            } else if percent > 80 {
                HealthStatus::Degraded
            } else {
                HealthStatus::Healthy
            };

            ComponentHealth {
                name: self.name().to_string(),
                status,
                message: Some(format!("Memory: {}MB / {}MB ({}%)", used_mb, total_mb, percent)),
                last_check: chrono::Utc::now(),
                metrics: [
                    ("used_mb".to_string(), serde_json::json!(used_mb)),
                    ("total_mb".to_string(), serde_json::json!(total_mb)),
                    ("percent".to_string(), serde_json::json!(percent)),
                ].into(),
            }
        }
    }

    /// Check CPU usage.
    pub struct CpuCheck {
        pub max_percent: f32,
    }

    impl HealthCheck for CpuCheck {
        fn name(&self) -> &str {
            "cpu"
        }

        fn check(&self) -> ComponentHealth {
            let mut sys = sysinfo::System::new_all();
            sys.refresh_cpu_all();
            std::thread::sleep(Duration::from_millis(100));
            sys.refresh_cpu_all();

            let total_percent: f32 = sys.cpus().iter().map(|c| c.cpu_usage()).sum::<f32>() / sys.cpus().len() as f32;

            let status = if total_percent > self.max_percent {
                HealthStatus::Unhealthy
            } else if total_percent > self.max_percent * 0.8 {
                HealthStatus::Degraded
            } else {
                HealthStatus::Healthy
            };

            ComponentHealth {
                name: self.name().to_string(),
                status,
                message: Some(format!("CPU: {:.1}%", total_percent)),
                last_check: chrono::Utc::now(),
                metrics: [
                    ("percent".to_string(), serde_json::json!(total_percent)),
                ].into(),
            }
        }
    }

    /// Check disk space.
    pub struct DiskCheck {
        pub path: std::path::PathBuf,
        pub min_free_gb: u64,
    }

    impl HealthCheck for DiskCheck {
        fn name(&self) -> &str {
            "disk"
        }

        fn check(&self) -> ComponentHealth {
            let mut sys = sysinfo::System::new_all();
            sys.refresh_disks();

            let disk = sys.disks().iter()
                .find(|d| d.mount_point() == self.path)
                .or_else(|| sys.disks().first());

            if let Some(disk) = disk {
                let free_gb = disk.available_space() / 1024 / 1024 / 1024;
                let total_gb = disk.total_space() / 1024 / 1024 / 1024;

                let status = if free_gb < self.min_free_gb {
                    HealthStatus::Unhealthy
                } else if free_gb < self.min_free_gb * 2 {
                    HealthStatus::Degraded
                } else {
                    HealthStatus::Healthy
                };

                ComponentHealth {
                    name: self.name().to_string(),
                    status,
                    message: Some(format!("Disk: {}GB free / {}GB total", free_gb, total_gb)),
                    last_check: chrono::Utc::now(),
                    metrics: [
                        ("free_gb".to_string(), serde_json::json!(free_gb)),
                        ("total_gb".to_string(), serde_json::json!(total_gb)),
                    ].into(),
                }
            } else {
                ComponentHealth {
                    name: self.name().to_string(),
                    status: HealthStatus::Unknown,
                    message: Some("No disk found".to_string()),
                    last_check: chrono::Utc::now(),
                    metrics: HashMap::new(),
                }
            }
        }
    }

    /// Check network connectivity.
    pub struct NetworkCheck {
        pub host: String,
        pub port: u16,
        pub timeout: Duration,
    }

    impl HealthCheck for NetworkCheck {
        fn name(&self) -> &str {
            "network"
        }

        fn check(&self) -> ComponentHealth {
            let addr = format!("{}:{}", self.host, self.port);
            let start = Instant::now();
            let result = std::net::TcpStream::connect_timeout(&addr.parse().unwrap(), self.timeout);
            let latency = start.elapsed();

            match result {
                Ok(_) => ComponentHealth {
                    name: self.name().to_string(),
                    status: HealthStatus::Healthy,
                    message: Some(format!("Connected to {} in {:?}", addr, latency)),
                    last_check: chrono::Utc::now(),
                    metrics: [
                        ("latency_ms".to_string(), serde_json::json!(latency.as_millis())),
                    ].into(),
                },
                Err(e) => ComponentHealth {
                    name: self.name().to_string(),
                    status: HealthStatus::Unhealthy,
                    message: Some(format!("Failed to connect to {}: {}", addr, e)),
                    last_check: chrono::Utc::now(),
                    metrics: HashMap::new(),
                }
            }
        }
    }

    /// Check database connectivity.
    pub struct DatabaseCheck {
        pub connection_string: String,
    }

    impl HealthCheck for DatabaseCheck {
        fn name(&self) -> &str {
            "database"
        }

        fn check(&self) -> ComponentHealth {
            // This would need a database connection pool in practice
            // For now, return unknown
            ComponentHealth {
                name: self.name().to_string(),
                status: HealthStatus::Unknown,
                message: Some("Database check not implemented".to_string()),
                last_check: chrono::Utc::now(),
                metrics: HashMap::new(),
            }
        }
    }
}

/// Profiler integration.
pub mod profiler {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    static PROFILING_ACTIVE: AtomicBool = AtomicBool::new(false);

    /// Start CPU profiling.
    pub fn start_cpu_profiling() -> Result<(), String> {
        if PROFILING_ACTIVE.swap(true, Ordering::SeqCst) {
            return Err("Profiling already active".to_string());
        }

        #[cfg(feature = "pprof")]
        {
            pprof::profiling::start_profiling().map_err(|e| e.to_string())?;
        }

        Ok(())
    }

    /// Stop CPU profiling and return profile data.
    pub fn stop_cpu_profiling() -> Result<Vec<u8>, String> {
        if !PROFILING_ACTIVE.swap(false, Ordering::SeqCst) {
            return Err("Profiling not active".to_string());
        }

        #[cfg(feature = "pprof")]
        {
            let report = pprof::profiling::stop_profiling().map_err(|e| e.to_string())?;
            let mut output = Vec::new();
            report.pb(&mut output).map_err(|e| e.to_string())?;
            Ok(output)
        }

        #[cfg(not(feature = "pprof"))]
        {
            Err("pprof feature not enabled".to_string())
        }
    }

    /// Start heap profiling.
    pub fn start_heap_profiling() -> Result<(), String> {
        #[cfg(feature = "dhat-heap")]
        {
            dhat::Profiler::new_heap();
            Ok(())
        }
        #[cfg(not(feature = "dhat-heap"))]
        {
            Err("dhat-heap feature not enabled".to_string())
        }
    }
}