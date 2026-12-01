//! Anthropic provider implementation.

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sena_core::error::CoreError;
use crate::traits::*;

/// Anthropic provider.
pub struct AnthropicProvider {
    client: Client,
    config: ProviderConfig,
    base_url: String,
}

impl AnthropicProvider {
    pub fn new(config: ProviderConfig) -> Self {
        let base_url = config.endpoint.trim_end_matches('/').to_string();
        let mut headers = reqwest::header::HeaderMap::new();
        if let Some(api_key) = &config.api_key {
            headers.insert(
                reqwest::header::AUTHORIZATION,
                format!("Bearer {}", api_key).parse().unwrap(),
            );
        }
        headers.insert(
            "anthropic-version",
            "2023-06-01".parse().unwrap(),
        );

        let client = Client::builder()
            .default_headers(headers)
            .build()
            .unwrap();

        Self {
            client,
            config,
            base_url,
        }
    }

    fn api_url(&self, path: &str) -> String {
        format!("{}/v1/{}", self.base_url, path.trim_start_matches('/'))
    }
}

#[async_trait]
impl AIProvider for AnthropicProvider {
    fn provider_type(&self) -> ProviderType {
        ProviderType::Anthropic
    }

    fn model(&self) -> &str {
        &self.config.model
    }

    fn is_available(&self) -> bool {
        self.config.api_key.is_some()
    }

    async fn chat_completion(
        &self,
        messages: Vec<ChatMessage>,
        temperature: f32,
    ) -> Result<String, CoreError> {
        let request = AnthropicRequest {
            model: self.config.model.clone(),
            messages: messages.into_iter().map(|m| AnthropicMessage {
                role: match m.role {
                    Role::System => "system".to_string(),
                    Role::User => "user".to_string(),
                    Role::Assistant => "assistant".to_string(),
                    _ => "user".to_string(),
                },
                content: m.content,
            }).collect(),
            max_tokens: self.config.max_tokens,
            temperature: Some(temperature),
            top_p: self.config.top_p,
        };

        let response = self.send_request(request).await?;
        Ok(response.content.first()
            .map(|c| c.text.clone())
            .unwrap_or_default())
    }

    async fn chat_completion_full(
        &self,
        request: ChatCompletionRequest,
    ) -> Result<ChatCompletionResponse, CoreError> {
        let anthropic_request = AnthropicRequest {
            model: request.model,
            messages: request.messages.into_iter().map(|m| AnthropicMessage {
                role: match m.role {
                    Role::System => "system".to_string(),
                    Role::User => "user".to_string(),
                    Role::Assistant => "assistant".to_string(),
                    _ => "user".to_string(),
                },
                content: m.content,
            }).collect(),
            max_tokens: request.max_tokens.unwrap_or(self.config.max_tokens),
            temperature: request.temperature,
            top_p: request.top_p,
        };

        let response = self.send_request(anthropic_request).await?;
        
        Ok(ChatCompletionResponse {
            id: response.id,
            object: "chat.completion".to_string(),
            created: chrono::Utc::now().timestamp() as u64,
            model: response.model,
            choices: vec![Choice {
                index: 0,
                message: ChatMessage {
                    role: Role::Assistant,
                    content: response.content.first().map(|c| c.text.clone()).unwrap_or_default(),
                    name: None,
                },
                finish_reason: response.stop_reason.unwrap_or_else(|| "end_turn".to_string()),
            }],
            usage: Usage {
                prompt_tokens: response.usage.input_tokens,
                completion_tokens: response.usage.output_tokens,
                total_tokens: response.usage.input_tokens + response.usage.output_tokens,
            },
        })
    }

    async fn list_models(&self) -> Result<Vec<String>, CoreError> {
        // Anthropic doesn't have a models endpoint
        Ok(vec![self.config.model.clone()])
    }

    async fn health_check(&self) -> Result<bool, CoreError> {
        // Simple health check by trying a minimal request
        let request = AnthropicRequest {
            model: self.config.model.clone(),
            messages: vec![AnthropicMessage {
                role: "user".to_string(),
                content: "Hi".to_string(),
            }],
            max_tokens: Some(10),
            temperature: Some(0.0),
            top_p: None,
        };

        match self.send_request(request).await {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }
}

impl AnthropicProvider {
    async fn send_request(&self, request: AnthropicRequest) -> Result<AnthropicResponse, CoreError> {
        let url = self.api_url("messages");
        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| CoreError::LlmProviderError {
                provider: "Anthropic".to_string(),
                error: e.to_string(),
            })?;

        if !response.status().is_success() {
            let error = response.text().await.unwrap_or_default();
            return Err(CoreError::LlmProviderError {
                provider: "Anthropic".to_string(),
                error: format!("API error: {}", error),
            });
        }

        let anthropic_response: AnthropicResponse = response.json().await
            .map_err(|e| CoreError::LlmProviderError {
                provider: "Anthropic".to_string(),
                error: format!("Failed to parse response: {}", e),
            })?;

        Ok(anthropic_response)
    }
}

/// Anthropic request.
#[derive(Serialize)]
struct AnthropicRequest {
    model: String,
    messages: Vec<AnthropicMessage>,
    max_tokens: u32,
    temperature: Option<f32>,
    top_p: Option<f32>,
}

/// Anthropic message.
#[derive(Serialize)]
struct AnthropicMessage {
    role: String,
    content: String,
}

/// Anthropic response.
#[derive(Deserialize)]
struct AnthropicResponse {
    id: String,
    model: String,
    content: Vec<AnthropicContent>,
    stop_reason: Option<String>,
    usage: AnthropicUsage,
}

/// Anthropic content.
#[derive(Deserialize)]
struct AnthropicContent {
    r#type: String,
    text: String,
}

/// Anthropic usage.
#[derive(Deserialize)]
struct AnthropicUsage {
    input_tokens: u32,
    output_tokens: u32,
}