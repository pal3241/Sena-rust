//! Metrics collection and export.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use metrics::{counter, gauge, histogram, Unit, Key, KeyName, Metadata, Recorder, SharedRecorder, describe_counter, describe_gauge, describe_histogram};
use metrics_exporter_prometheus::PrometheusBuilder;
use crate::settings::MetricsConfig;
use crate::error::ObservabilityError;
use parking_lot::RwLock;
use once_cell::sync::Lazy;

/// Global metrics recorder.
static GLOBAL_RECORDER: Lazy<Arc<MetricsRecorder>> = Lazy::new(|| {
    Arc::new(MetricsRecorder::new())
});

/// Custom metrics recorder with labels support.
#[derive(Debug)]
pub struct MetricsRecorder {
    inner: metrics::SharedRecorder,
    labels: RwLock<HashMap<String, String>>,
}

impl MetricsRecorder {
    fn new() -> Self {
        Self {
            inner: metrics::recorder(),
            labels: RwLock::new(HashMap::new()),
        }
    }

    /// Set global labels that apply to all metrics.
    pub fn set_global_labels(&self, labels: HashMap<String, String>) {
        *self.labels.write() = labels;
    }

    /// Add a global label.
    pub fn add_global_label(&self, key: impl Into<String>, value: impl Into<String>) {
        self.labels.write().insert(key.into(), value.into());
    }
}

impl Recorder for MetricsRecorder {
    fn register_counter(&self, key: &KeyName, unit: Option<Unit>, description: Option<&'static str>) -> metrics::CounterFn {
        self.inner.register_counter(key, unit, description)
    }

    fn register_gauge(&self, key: &KeyName, unit: Option<Unit>, description: Option<&'static str>) -> metrics::GaugeFn {
        self.inner.register_gauge(key, unit, description)
    }

    fn register_histogram(&self, key: &KeyName, unit: Option<Unit>, description: Option<&'static str>) -> metrics::HistogramFn {
        self.inner.register_histogram(key, unit, description)
    }

    fn increment_counter(&self, key: &KeyName, value: u64) {
        let mut full_key = key.clone();
        for (k, v) in self.labels.read().iter() {
            full_key = full_key.with_label(k, v);
        }
        self.inner.increment_counter(&full_key, value);
    }

    fn update_gauge(&self, key: &KeyName, value: f64) {
        let mut full_key = key.clone();
        for (k, v) in self.labels.read().iter() {
            full_key = full_key.with_label(k, v);
        }
        self.inner.update_gauge(&full_key, value);
    }

    fn record_histogram(&self, key: &KeyName, value: f64) {
        let mut full_key = key.clone();
        for (k, v) in self.labels.read().iter() {
            full_key = full_key.with_label(k, v);
        }
        self.inner.record_histogram(&full_key, value);
    }
}

/// Initialize metrics from configuration.
pub fn init_metrics(config: &MetricsConfig) -> Result<(), ObservabilityError> {
    if !config.enabled {
        return Ok(());
    }

    let builder = PrometheusBuilder::new()
        .with_http_listener(config.endpoint.parse()?)
        .add_global_label("service", config.prefix.clone());

    builder.install()?;

    // Register standard metrics
    register_standard_metrics();

    Ok(())
}

/// Register standard Sena metrics.
fn register_standard_metrics() {
    // Agent metrics
    describe_counter!("sena_agents_total", Unit::Count, "Total number of agents");
    describe_gauge!("sena_agents_active", Unit::Count, "Number of active agents");
    describe_counter!("sena_agent_events_total", Unit::Count, "Total agent events");
    describe_histogram!("sena_agent_decision_latency", Unit::Milliseconds, "Agent decision latency");

    // Task metrics
    describe_counter!("sena_tasks_total", Unit::Count, "Total tasks");
    describe_counter!("sena_tasks_completed", Unit::Count, "Completed tasks");
    describe_counter!("sena_tasks_failed", Unit::Count, "Failed tasks");
    describe_gauge!("sena_tasks_active", Unit::Count, "Active tasks");
    describe_histogram!("sena_task_duration", Unit::Milliseconds, "Task duration");

    // Group metrics
    describe_gauge!("sena_groups_active", Unit::Count, "Active groups");
    describe_counter!("sena_group_formations_total", Unit::Count, "Group formations");
    describe_counter!("sena_help_requests_total", Unit::Count, "Help requests");
    describe_counter!("sena_handoffs_total", Unit::Count, "Task handoffs");
    describe_histogram!("sena_handoff_duration", Unit::Milliseconds, "Handoff duration");

    // Memory metrics
    describe_gauge!("sena_memory_entries", Unit::Count, "Memory entries");
    describe_counter!("sena_knowledge_validated_total", Unit::Count, "Validated knowledge");
    describe_histogram!("sena_retrieval_latency", Unit::Milliseconds, "Memory retrieval latency");

    // LLM metrics
    describe_counter!("sena_llm_requests_total", Unit::Count, "LLM requests");
    describe_counter!("sena_llm_errors_total", Unit::Count, "LLM errors");
    describe_histogram!("sena_llm_latency", Unit::Milliseconds, "LLM request latency");
    describe_histogram!("sena_llm_tokens_used", Unit::Count, "LLM tokens used");

    // Action metrics
    describe_counter!("sena_actions_total", Unit::Count, "Actions executed");
    describe_counter!("sena_actions_failed", Unit::Count, "Failed actions");
    describe_histogram!("sena_action_latency", Unit::Milliseconds, "Action execution latency");

    // Safety metrics
    describe_counter!("sena_safety_rejections_total", Unit::Count, "Safety gate rejections");
    describe_counter!("sena_policy_violations_total", Unit::Count, "Policy violations");

    // System metrics
    describe_gauge!("sena_memory_usage_bytes", Unit::Bytes, "Memory usage");
    describe_gauge!("sena_cpu_usage_percent", Unit::Percent, "CPU usage");
    describe_histogram!("sena_gc_duration", Unit::Milliseconds, "GC duration");
}

/// Get the global metrics recorder.
pub fn global_recorder() -> Arc<MetricsRecorder> {
    GLOBAL_RECORDER.clone()
}

/// Counter metric helper.
pub struct Counter {
    name: &'static str,
    labels: HashMap<String, String>,
}

impl Counter {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            labels: HashMap::new(),
        }
    }

    pub fn with_label(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.labels.insert(key.into(), value.into());
        self
    }

    pub fn increment(&self, value: u64) {
        let mut key = Key::from_name(self.name);
        for (k, v) in &self.labels {
            key = key.with_label(k, v);
        }
        counter!(key, value);
    }

    pub fn increment_by(&self, value: u64) {
        self.increment(value);
    }
}

/// Gauge metric helper.
pub struct Gauge {
    name: &'static str,
    labels: HashMap<String, String>,
}

impl Gauge {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            labels: HashMap::new(),
        }
    }

    pub fn with_label(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.labels.insert(key.into(), value.into());
        self
    }

    pub fn set(&self, value: f64) {
        let mut key = Key::from_name(self.name);
        for (k, v) in &self.labels {
            key = key.with_label(k, v);
        }
        gauge!(key, value);
    }

    pub fn increment(&self, value: f64) {
        let mut key = Key::from_name(self.name);
        for (k, v) in &self.labels {
            key = key.with_label(k, v);
        }
        gauge!(key, value);
    }

    pub fn decrement(&self, value: f64) {
        self.increment(-value);
    }
}

/// Histogram metric helper.
pub struct Histogram {
    name: &'static str,
    labels: HashMap<String, String>,
}

impl Histogram {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            labels: HashMap::new(),
        }
    }

    pub fn with_label(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.labels.insert(key.into(), value.into());
        self
    }

    pub fn record(&self, value: f64) {
        let mut key = Key::from_name(self.name);
        for (k, v) in &self.labels {
            key = key.with_label(k, v);
        }
        histogram!(key, value);
    }

    pub fn record_duration(&self, duration: Duration) {
        self.record(duration.as_millis() as f64);
    }
}

/// Timer for measuring durations.
pub struct Timer {
    start: Instant,
    histogram: Histogram,
}

impl Timer {
    pub fn new(histogram: Histogram) -> Self {
        Self {
            start: Instant::now(),
            histogram,
        }
    }

    pub fn stop(self) {
        self.histogram.record_duration(self.start.elapsed());
    }

    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }
}

/// Start a timer for a histogram.
pub fn start_timer(histogram: Histogram) -> Timer {
    Timer::new(histogram)
}

/// Convenience macros for common metrics.
#[macro_export]
macro_rules! inc_counter {
    ($name:expr) => {
        $crate::metrics::Counter::new($name).increment(1)
    };
    ($name:expr, $($key:expr => $value:expr),+ $(,)?) => {
        $crate::metrics::Counter::new($name)
            $(.with_label($key, $value))+
            .increment(1)
    };
}

#[macro_export]
macro_rules! set_gauge {
    ($name:expr, $value:expr) => {
        $crate::metrics::Gauge::new($name).set($value as f64)
    };
    ($name:expr, $value:expr, $($key:expr => $val:expr),+ $(,)?) => {
        $crate::metrics::Gauge::new($name)
            $(.with_label($key, $val))+
            .set($value as f64)
    };
}

#[macro_export]
macro_rules! record_histogram {
    ($name:expr, $value:expr) => {
        $crate::metrics::Histogram::new($name).record($value as f64)
    };
    ($name:expr, $value:expr, $($key:expr => $val:expr),+ $(,)?) => {
        $crate::metrics::Histogram::new($name)
            $(.with_label($key, $val))+
            .record($value as f64)
    };
}

/// Record agent metrics.
pub fn record_agent_metrics(agent_id: &sena_core::identity::AgentId, status: &str) {
    inc_counter!("sena_agents_total", "status" => status);
    set_gauge!("sena_agents_active", 1, "agent_id" => agent_id.to_string());
}

/// Record task metrics.
pub fn record_task_metrics(task_id: &sena_core::identity::TaskId, status: &str, duration_ms: Option<u64>) {
    inc_counter!("sena_tasks_total", "status" => status);
    if let Some(duration) = duration_ms {
        record_histogram!("sena_task_duration", duration, "task_id" => task_id.to_string());
    }
}

/// Record group metrics.
pub fn record_group_metrics(group_id: &sena_core::identity::GroupId, event: &str) {
    inc_counter!("sena_group_events_total", "group_id" => group_id.to_string(), "event" => event);
}

/// Record LLM metrics.
pub fn record_llm_metrics(provider: &str, success: bool, latency_ms: u64, tokens: u32) {
    inc_counter!("sena_llm_requests_total", "provider" => provider, "success" => success.to_string());
    record_histogram!("sena_llm_latency", latency_ms, "provider" => provider);
    record_histogram!("sena_llm_tokens_used", tokens, "provider" => provider);
}

/// Record action metrics.
pub fn record_action_metrics(action_type: &str, success: bool, latency_ms: u64) {
    inc_counter!("sena_actions_total", "action_type" => action_type, "success" => success.to_string());
    record_histogram!("sena_action_latency", latency_ms, "action_type" => action_type);
}

/// Record safety metrics.
pub fn record_safety_rejection(reason: &str) {
    inc_counter!("sena_safety_rejections_total", "reason" => reason);
}

/// Record policy violation.
pub fn record_policy_violation(policy: &str) {
    inc_counter!("sena_policy_violations_total", "policy" => policy);
}