//! Request router for AI requests.

use sena_ai_provider::{ProviderType, ChatCompletionRequest};

/// Request router for directing requests to appropriate providers.
pub struct RequestRouter {
    routing_rules: Vec<RoutingRule>,
}

/// Routing rule.
#[derive(Debug, Clone)]
pub struct RoutingRule {
    pub condition: RoutingCondition,
    pub target_provider: ProviderType,
    pub priority: i32,
}

/// Routing condition.
#[derive(Debug, Clone)]
pub enum RoutingCondition {
    Always,
    ModelContains(String),
    RequestType(RequestType),
    TokenBudgetAbove(u32),
    Custom(fn(&ChatCompletionRequest) -> bool),
}

/// Request type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestType {
    Chat,
    Planning,
    Analysis,
    Embedding,
    Classification,
}

impl RequestRouter {
    pub fn new() -> Self {
        Self {
            routing_rules: Vec::new(),
        }
    }

    pub fn add_rule(&mut self, rule: RoutingRule) {
        self.routing_rules.push(rule);
    }

    /// Route request to provider.
    pub fn route(&self, request: &ChatCompletionRequest) -> Option<ProviderType> {
        let mut matched: Vec<_> = self.routing_rules.iter()
            .filter(|r| self.matches_condition(&r.condition, request))
            .collect();

        matched.sort_by_key(|r| -r.priority);

        matched.first().map(|r| r.target_provider)
    }

    fn matches_condition(&self, condition: &RoutingCondition, request: &ChatCompletionRequest) -> bool {
        match condition {
            RoutingCondition::Always => true,
            RoutingCondition::ModelContains(substr) => request.model.contains(substr),
            RoutingCondition::RequestType(req_type) => {
                // Would need request type in request
                true
            }
            RoutingCondition::TokenBudgetAbove(threshold) => {
                request.max_tokens.unwrap_or(0) >= threshold
            }
            RoutingCondition::Custom(func) => func(request),
        }
    }
}

impl Default for RequestRouter {
    fn default() -> Self {
        Self::new()
    }
}