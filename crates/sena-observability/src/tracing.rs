//! Distributed tracing support.

use std::collections::HashMap;
use std::sync::Arc;
use tracing::{Span, span, Level, Subscriber};
use tracing_subscriber::layer::{Context, Layer};
use tracing_subscriber::registry::LookupSpan;
use opentelemetry::{
    global, trace::TracerProvider, KeyValue, trace::TraceContextExt,
};
use opentelemetry_sdk::trace::{TracerProvider as SdkTracerProvider, Sampler, Config};
use opentelemetry_otlp::WithExportConfig;
use crate::settings::TracingConfig;
use crate::error::ObservabilityError;

/// Initialize tracing from configuration.
pub fn init_tracing(config: &TracingConfig) -> Result<Option<SdkTracerProvider>, ObservabilityError> {
    if !config.enabled {
        return Ok(None);
    }

    let mut tracer_provider_builder = SdkTracerProvider::builder()
        .with_sampler(Sampler::TraceIdRatioBased(config.sample_rate as f64));

    if let Some(endpoint) = &config.endpoint {
        let exporter = opentelemetry_otlp::new_exporter()
            .tonic()
            .with_endpoint(endpoint)
            .with_timeout(std::time::Duration::from_secs(config.export_timeout_secs));

        tracer_provider_builder = tracer_provider_builder.with_batch_exporter(exporter);
    }

    let tracer_provider = tracer_provider_builder.build();
    global::set_tracer_provider(tracer_provider.clone());

    Ok(Some(tracer_provider))
}

/// Create a tracer for a component.
pub fn tracer(component: &str) -> opentelemetry::trace::Tracer {
    global::tracer(component)
}

/// Start a new trace span.
pub fn start_span(name: &str, level: Level, attributes: &[(&str, &dyn std::fmt::Debug)]) -> Span {
    let mut span = span!(level, name);
    for (key, value) in attributes {
        span.record(key, &format!("{:?}", value));
    }
    span.entered()
}

/// Start a span as a child of the current span.
pub fn start_child_span(name: &str, level: Level, attributes: &[(&str, &dyn std::fmt::Debug)]) -> Span {
    let mut span = span!(level, name);
    for (key, value) in attributes {
        span.record(key, &format!("{:?}", value));
    }
    span.entered()
}

/// Span attributes for common Sena operations.
pub mod attributes {
    pub const AGENT_ID: &str = "sena.agent_id";
    pub const GROUP_ID: &str = "sena.group_id";
    pub const SWARM_ID: &str = "sena.swarm_id";
    pub const TASK_ID: &str = "sena.task_id";
    pub const DECISION_ID: &str = "sena.decision_id";
    pub const HANDOFF_ID: &str = "sena.handoff_id";
    pub const HELP_REQUEST_ID: &str = "sena.help_request_id";
    pub const KNOWLEDGE_ID: &str = "sena.knowledge_id";
    pub const STRATEGY_ID: &str = "sena.strategy_id";
    pub const EXPERIENCE_ID: &str = "sena.experience_id";

    pub const OPERATION: &str = "sena.operation";
    pub const RESULT: &str = "sena.result";
    pub const ERROR: &str = "sena.error";
    pub const DURATION_MS: &str = "sena.duration_ms";

    pub const LLM_PROVIDER: &str = "sena.llm.provider";
    pub const LLM_MODEL: &str = "sena.llm.model";
    pub const LLM_TOKENS: &str = "sena.llm.tokens";
    pub const LLM_COST: &str = "sena.llm.cost";

    pub const ACTION_TYPE: &str = "sena.action.type";
    pub const ACTION_TARGET: &str = "sena.action.target";
    pub const ACTION_SUCCESS: &str = "sena.action.success";

    pub const SAFETY_CHECK: &str = "sena.safety.check";
    pub const SAFETY_RESULT: &str = "sena.safety.result";
    pub const SAFETY_RISK_LEVEL: &str = "sena.safety.risk_level";

    pub const MEMORY_LEVEL: &str = "sena.memory.level";
    pub const MEMORY_OPERATION: &str = "sena.memory.operation";
    pub const MEMORY_ENTRIES: &str = "sena.memory.entries";
}

/// Helper to create spans with standard Sena attributes.
pub struct SenaSpanBuilder {
    name: String,
    level: Level,
    attributes: HashMap<String, String>,
}

impl SenaSpanBuilder {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            level: Level::INFO,
            attributes: HashMap::new(),
        }
    }

    pub fn level(mut self, level: Level) -> Self {
        self.level = level;
        self
    }

    pub fn agent_id(mut self, agent_id: &sena_core::identity::AgentId) -> Self {
        self.attributes.insert(attributes::AGENT_ID.to_string(), agent_id.to_string());
        self
    }

    pub fn group_id(mut self, group_id: &sena_core::identity::GroupId) -> Self {
        self.attributes.insert(attributes::GROUP_ID.to_string(), group_id.to_string());
        self
    }

    pub fn task_id(mut self, task_id: &sena_core::identity::TaskId) -> Self {
        self.attributes.insert(attributes::TASK_ID.to_string(), task_id.to_string());
        self
    }

    pub fn operation(mut self, operation: impl Into<String>) -> Self {
        self.attributes.insert(attributes::OPERATION.to_string(), operation.into());
        self
    }

    pub fn attribute(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.attributes.insert(key.into(), value.into());
        self
    }

    pub fn build(self) -> Span {
        let mut span = span!(self.level, self.name);
        for (key, value) in self.attributes {
            span.record(&key, &value);
        }
        span.entered()
    }

    pub fn start(self) -> Span {
        self.build()
    }
}

/// Extension trait for adding Sena attributes to spans.
pub trait SenaSpanExt {
    fn set_agent_id(&mut self, agent_id: &sena_core::identity::AgentId);
    fn set_group_id(&mut self, group_id: &sena_core::identity::GroupId);
    fn set_task_id(&mut self, task_id: &sena_core::identity::TaskId);
    fn set_decision_id(&mut self, decision_id: &sena_core::identity::DecisionId);
    fn set_operation(&mut self, operation: impl Into<String>);
    fn set_result(&mut self, success: bool);
    fn set_error(&mut self, error: impl std::fmt::Display);
    fn set_duration_ms(&mut self, duration_ms: u64);
    fn set_llm_info(&mut self, provider: &str, model: &str, tokens: u32);
    fn set_action_info(&mut self, action_type: &str, target: &str, success: bool);
    fn set_safety_info(&mut self, check: &str, result: &str, risk_level: &str);
    fn set_memory_info(&mut self, level: &str, operation: &str, entries: u64);
}

impl SenaSpanExt for Span {
    fn set_agent_id(&mut self, agent_id: &sena_core::identity::AgentId) {
        self.record(attributes::AGENT_ID, &agent_id.to_string());
    }

    fn set_group_id(&mut self, group_id: &sena_core::identity::GroupId) {
        self.record(attributes::GROUP_ID, &group_id.to_string());
    }

    fn set_task_id(&mut self, task_id: &sena_core::identity::TaskId) {
        self.record(attributes::TASK_ID, &task_id.to_string());
    }

    fn set_decision_id(&mut self, decision_id: &sena_core::identity::DecisionId) {
        self.record(attributes::DECISION_ID, &decision_id.to_string());
    }

    fn set_operation(&mut self, operation: impl Into<String>) {
        self.record(attributes::OPERATION, &operation.into());
    }

    fn set_result(&mut self, success: bool) {
        self.record(attributes::RESULT, &success.to_string());
    }

    fn set_error(&mut self, error: impl std::fmt::Display) {
        self.record(attributes::ERROR, &error.to_string());
    }

    fn set_duration_ms(&mut self, duration_ms: u64) {
        self.record(attributes::DURATION_MS, &duration_ms.to_string());
    }

    fn set_llm_info(&mut self, provider: &str, model: &str, tokens: u32) {
        self.record(attributes::LLM_PROVIDER, provider);
        self.record(attributes::LLM_MODEL, model);
        self.record(attributes::LLM_TOKENS, &tokens.to_string());
    }

    fn set_action_info(&mut self, action_type: &str, target: &str, success: bool) {
        self.record(attributes::ACTION_TYPE, action_type);
        self.record(attributes::ACTION_TARGET, target);
        self.record(attributes::ACTION_SUCCESS, &success.to_string());
    }

    fn set_safety_info(&mut self, check: &str, result: &str, risk_level: &str) {
        self.record(attributes::SAFETY_CHECK, check);
        self.record(attributes::SAFETY_RESULT, result);
        self.record(attributes::SAFETY_RISK_LEVEL, risk_level);
    }

    fn set_memory_info(&mut self, level: &str, operation: &str, entries: u64) {
        self.record(attributes::MEMORY_LEVEL, level);
        self.record(attributes::MEMORY_OPERATION, operation);
        self.record(attributes::MEMORY_ENTRIES, &entries.to_string());
    }
}

/// Context propagation for distributed tracing.
pub mod propagation {
    use super::*;
    use opentelemetry::trace::TraceContextExt;
    use opentelemetry::Context;

    /// Inject trace context into a carrier.
    pub fn inject_context(carrier: &mut HashMap<String, String>) {
        let context = Context::current();
        global::get_text_map_propagator(|propagator| {
            propagator.inject_context(&context, carrier);
        });
    }

    /// Extract trace context from a carrier.
    pub fn extract_context(carrier: &HashMap<String, String>) -> Context {
        let mut context = Context::current();
        global::get_text_map_propagator(|propagator| {
            context = propagator.extract(carrier);
        });
        context
    }

    /// Start a span with extracted context.
    pub fn start_span_with_context(name: &str, carrier: &HashMap<String, String>) -> Span {
        let context = extract_context(carrier);
        let mut span = span!(Level::INFO, name);
        span.set_parent(context.span());
        span.entered()
    }
}