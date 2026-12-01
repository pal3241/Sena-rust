//! Observability errors.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ObservabilityError {
    #[error("Logging initialization failed: {0}")]
    LoggingInit(String),

    #[error("Metrics initialization failed: {0}")]
    MetricsInit(String),

    #[error("Tracing initialization failed: {0}")]
    TracingInit(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("OpenTelemetry error: {0}")]
    OpenTelemetryError(String),

    #[error("Prometheus error: {0}")]
    PrometheusError(#[from] metrics_exporter_prometheus::BuildError),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
}