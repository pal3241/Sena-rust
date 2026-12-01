//! AI Orchestrator - coordinates AI requests with fallback, budgeting, and validation.

use std::sync::Arc;
use sena_core::identity::{AgentId, TaskId};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_ai_provider::{AIProvider, ProviderManager, ProviderType, ChatMessage, Role, ChatCompletionRequest};
use sena_ai_provider::circuit_breaker::CircuitBreaker;
use sena_ai_provider::rate_limiter::RateLimiter;
use crate::budget::TokenBudget;
use crate::router::RequestRouter;

/// AI Orchestrator for managing AI requests.
pub struct AIOrchestrator {
    provider_manager: Arc<ProviderManager>,
    circuit_breakers: std::collections::HashMap<ProviderType, CircuitBreaker>,
    rate_limiters: std::collections::HashMap<ProviderType, RateLimiter>,
    token_budget: Arc<TokenBudget>,
    router: RequestRouter,
    config: OrchestratorConfig,
}

/// Orchestrator configuration.
#[derive(Debug, Clone)]
pub struct OrchestratorConfig {
    pub default_provider: ProviderType,
    pub fallback_providers: Vec<ProviderType>,
    pub max_retries: u32,
    pub request_timeout_secs: u64,
    pub enable_circuit_breaker: bool,
    pub enable_rate_limiting: bool,
    pub enable_token_budget: bool,
}

impl Default for OrchestratorConfig {
    fn default() -> Self {
        Self {
            default_provider: crate::ProviderType::Ollama,
            fallback_providers: vec![crate::ProviderType::OpenAI],
            max_retries: 2,
            request_timeout_secs: 60,
            enable_circuit_breaker: true,
            enable_rate_limiting: true,
            enable_token_budget: true,
        }
    }
}

impl AIOrchestrator {
    pub fn new(
        provider_manager: Arc<ProviderManager>,
        config: OrchestratorConfig,
    ) -> Self {
        let mut circuit_breakers = std::collections::HashMap::new();
        let mut rate_limiters = std::collections::HashMap::new();

        for provider_type in [ProviderType::Ollama, ProviderType::OpenAI, ProviderType::Anthropic, ProviderType::NvidiaNim, ProviderType::Custom] {
            circuit_breakers.insert(provider_type, CircuitBreaker::new(Default::default()));
            rate_limiters.insert(provider_type, RateLimiter::new(Default::default()));
        }

        Self {
            provider_manager,
            circuit_breakers,
            rate_limiters,
            token_budget: Arc::new(TokenBudget::new(100000)), // 100k tokens/min default
            router: RequestRouter::new(),
            config,
        }
    }

    /// Execute a chat completion with full orchestration.
    pub async fn chat_completion(
        &self,
        messages: Vec<ChatMessage>,
        temperature: f32,
    ) -> Result<String, CoreError> {
        let request = ChatCompletionRequest {
            messages,
            model: "default".to_string(), // Will be set by provider
            temperature: Some(temperature),
            ..Default::default()
        };

        self.execute_with_fallback(request).await
    }

    /// Execute request with full fallback chain.
    async fn execute_with_fallback(
        &self,
        request: ChatCompletionRequest,
    ) -> Result<String, CoreError> {
        let providers = self.get_provider_chain();

        let mut last_error = None;
        for provider_type in providers {
            // Check circuit breaker
            if self.config.enable_circuit_breaker {
                let breaker = self.circuit_breakers.get(&provider_type).unwrap();
                if breaker.state() == crate::circuit_breaker::CircuitState::Open {
                    continue;
                }
            }

            // Check rate limiter
            if self.config.enable_rate_limiting {
                let limiter = self.rate_limiters.get(&provider_type).unwrap();
                if let Err(e) = limiter.check_request(request.max_tokens.unwrap_or(1000)).await {
                    last_error = Some(e);
                    continue;
                }
            }

            // Check token budget
            if self.config.enable_token_budget {
                if !self.token_budget.try_consume(request.max_tokens.unwrap_or(1000)).await {
                    last_error = Some(CoreError::TokenBudgetExceeded {
                        provider: format!("{:?}", provider_type),
                    });
                    continue;
                }
            }

            // Execute request
            if let Some(provider) = self.provider_manager.get_provider(provider_type) {
                let result = self.execute_request(provider, &request).await;
                match result {
                    Ok(response) => return Ok(response),
                    Err(e) => {
                        last_error = Some(e);
                        // Record failure for circuit breaker
                        if self.config.enable_circuit_breaker {
                            let breaker = self.circuit_breakers.get(&provider_type).unwrap();
                            breaker.on_failure().await;
                        }
                        continue;
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| CoreError::LlmProviderUnavailable {
            provider: "all".to_string(),
        }))
    }

    async fn execute_request(
        &self,
        provider: Arc<dyn crate::AIProvider>,
        request: &ChatCompletionRequest,
    ) -> Result<String, CoreError> {
        provider.chat_completion(request.messages.clone(), request.temperature.unwrap_or(0.3)).await
    }

    fn get_provider_chain(&self) -> Vec<ProviderType> {
        let mut chain = vec![self.config.default_provider];
        for p in &self.config.fallback_providers {
            if *p != self.config.default_provider {
                chain.push(*p);
            }
        }
        chain
    }
}