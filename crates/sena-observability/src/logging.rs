//! Structured logging and secret redaction.

use sena_config::ObservabilityConfig;
use sena_core::CoreError;
use tracing_subscriber::filter::LevelFilter;

const REDACTED: &str = "***";

/// Install the global tracing subscriber. Calling this more than once is a
/// no-op rather than an error, so tests and library consumers can call it.
pub fn init_observability(config: &ObservabilityConfig) -> Result<(), CoreError> {
    let level = config
        .level
        .parse::<LevelFilter>()
        .unwrap_or(LevelFilter::INFO);

    let builder = tracing_subscriber::fmt().with_max_level(level);

    let result = if config.json {
        builder.json().try_init()
    } else {
        builder.try_init()
    };

    // `try_init` only fails when a global subscriber already exists.
    let _ = result;
    Ok(())
}

/// Replace sensitive values before they reach a log sink.
pub fn redact_fields(fields: &[(&str, &str)]) -> Vec<(String, String)> {
    fields
        .iter()
        .map(|(key, value)| {
            let key_lower = key.to_ascii_lowercase();
            let sensitive = key_lower.contains("token")
                || key_lower.contains("secret")
                || key_lower.contains("password")
                || key_lower.contains("api_key");
            let value = if sensitive { REDACTED } else { value };
            ((*key).to_string(), value.to_string())
        })
        .collect()
}

/// A logger bound to one component name.
#[derive(Debug, Clone)]
pub struct ComponentLogger {
    component: String,
}

impl ComponentLogger {
    pub fn new(component: impl Into<String>) -> Self {
        Self {
            component: component.into(),
        }
    }

    pub fn component(&self) -> &str {
        &self.component
    }

    pub fn info(&self, message: &str, fields: &[(&str, &str)]) {
        tracing::info!(
            component = %self.component,
            fields = ?redact_fields(fields),
            "{message}"
        );
    }

    pub fn warn(&self, message: &str, fields: &[(&str, &str)]) {
        tracing::warn!(
            component = %self.component,
            fields = ?redact_fields(fields),
            "{message}"
        );
    }

    pub fn error(&self, message: &str, fields: &[(&str, &str)]) {
        tracing::error!(
            component = %self.component,
            fields = ?redact_fields(fields),
            "{message}"
        );
    }
}
