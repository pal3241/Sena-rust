//! Logging initialization and configuration.

use std::path::Path;
use tracing_subscriber::{
    fmt::{self, format::FmtSpan},
    layer::SubscriberExt,
    util::SubscriberInitExt,
    EnvFilter, Layer,
};
use tracing_appender::{rolling, non_blocking};
use crate::settings::LoggingConfig;
use crate::error::ObservabilityError;

/// Initialize logging from configuration.
pub fn init_logging(config: &LoggingConfig) -> Result<(), ObservabilityError> {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(&config.level));

    let fmt_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(config.include_thread)
        .with_thread_names(config.include_thread)
        .with_file(config.include_location)
        .with_line_number(config.include_location)
        .with_span_events(FmtSpan::CLOSE)
        .with_ansi(config.color);

    let fmt_layer = match config.format {
        crate::settings::LogFormat::Json => fmt_layer.json().boxed(),
        crate::settings::LogFormat::Text => fmt_layer.boxed(),
        crate::settings::LogFormat::Compact => fmt_layer.compact().boxed(),
    };

    match config.output {
        crate::settings::LogOutput::Stdout => {
            fmt_layer.with_writer(std::io::stdout).init();
        }
        crate::settings::LogOutput::Stderr => {
            fmt_layer.with_writer(std::io::stderr).init();
        }
        crate::settings::LogOutput::File => {
            if let Some(file_path) = &config.file_path {
                let file_appender = rolling::daily(
                    file_path.parent().unwrap_or(Path::new(".")),
                    file_path.file_name().unwrap_or_else(|| "sena.log".as_ref()),
                );
                let (non_blocking, _guard) = non_blocking(file_appender);
                fmt_layer.with_writer(non_blocking).with_ansi(false).init();
            } else {
                return Err(ObservabilityError::ConfigError("File path required for file output".to_string()));
            }
        }
        crate::settings::LogOutput::Both => {
            if let Some(file_path) = &config.file_path {
                let file_appender = rolling::daily(
                    file_path.parent().unwrap_or(Path::new(".")),
                    file_path.file_name().unwrap_or_else(|| "sena.log".as_ref()),
                );
                let (non_blocking_file, _guard_file) = non_blocking(file_appender);
                let (non_blocking_stdout, _guard_stdout) = non_blocking(std::io::stdout());

                let file_layer = fmt_layer.clone().with_writer(non_blocking_file).with_ansi(false);
                let stdout_layer = fmt_layer.with_writer(non_blocking_stdout);

                tracing_subscriber::registry()
                    .with(env_filter)
                    .with(file_layer)
                    .with(stdout_layer)
                    .init();
            } else {
                fmt_layer.with_writer(std::io::stdout).init();
            }
        }
    }

    Ok(())
}

/// Initialize logging with default configuration.
pub fn init_default_logging(level: &str) -> Result<(), ObservabilityError> {
    let config = LoggingConfig {
        level: level.to_string(),
        ..Default::default()
    };
    init_logging(&config)
}

/// Log a structured event.
pub fn log_event(
    level: tracing::Level,
    target: &str,
    message: &str,
    fields: &[(&str, &dyn std::fmt::Debug)],
) {
    let mut event = tracing::event!(level, target: target, message = %message);
    for (key, value) in fields {
        event = event.field(*key, value);
    }
}

/// Create a scoped logger for a component.
pub struct ComponentLogger {
    target: String,
}

impl ComponentLogger {
    pub fn new(component: &str) -> Self {
        Self {
            target: format!("sena::{}", component),
        }
    }

    pub fn trace(&self, message: &str, fields: &[(&str, &dyn std::fmt::Debug)]) {
        log_event(tracing::Level::TRACE, &self.target, message, fields);
    }

    pub fn debug(&self, message: &str, fields: &[(&str, &dyn std::fmt::Debug)]) {
        log_event(tracing::Level::DEBUG, &self.target, message, fields);
    }

    pub fn info(&self, message: &str, fields: &[(&str, &dyn std::fmt::Debug)]) {
        log_event(tracing::Level::INFO, &self.target, message, fields);
    }

    pub fn warn(&self, message: &str, fields: &[(&str, &dyn std::fmt::Debug)]) {
        log_event(tracing::Level::WARN, &self.target, message, fields);
    }

    pub fn error(&self, message: &str, fields: &[(&str, &dyn std::fmt::Debug)]) {
        log_event(tracing::Level::ERROR, &self.target, message, fields);
    }

    pub fn with_context<'a>(&'a self, fields: &'a [(&'a str, &'a dyn std::fmt::Debug)]) -> ScopedLogger<'a> {
        ScopedLogger {
            logger: self,
            fields,
        }
    }
}

/// Scoped logger with pre-set fields.
pub struct ScopedLogger<'a> {
    logger: &'a ComponentLogger,
    fields: &'a [(&'a str, &'a dyn std::fmt::Debug)],
}

impl<'a> ScopedLogger<'a> {
    pub fn trace(&self, message: &str, extra_fields: &[(&str, &dyn std::fmt::Debug)]) {
        let mut all_fields = self.fields.to_vec();
        all_fields.extend_from_slice(extra_fields);
        self.logger.trace(message, &all_fields);
    }

    pub fn debug(&self, message: &str, extra_fields: &[(&str, &dyn std::fmt::Debug)]) {
        let mut all_fields = self.fields.to_vec();
        all_fields.extend_from_slice(extra_fields);
        self.logger.debug(message, &all_fields);
    }

    pub fn info(&self, message: &str, extra_fields: &[(&str, &dyn std::fmt::Debug)]) {
        let mut all_fields = self.fields.to_vec();
        all_fields.extend_from_slice(extra_fields);
        self.logger.info(message, &all_fields);
    }

    pub fn warn(&self, message: &str, extra_fields: &[(&str, &dyn std::fmt::Debug)]) {
        let mut all_fields = self.fields.to_vec();
        all_fields.extend_from_slice(extra_fields);
        self.logger.warn(message, &all_fields);
    }

    pub fn error(&self, message: &str, extra_fields: &[(&str, &dyn std::fmt::Debug)]) {
        let mut all_fields = self.fields.to_vec();
        all_fields.extend_from_slice(extra_fields);
        self.logger.error(message, &all_fields);
    }
}