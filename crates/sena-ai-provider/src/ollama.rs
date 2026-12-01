//! Ollama provider implementation.

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sena_core::error::CoreError;
use crate::traits::*;

/// Ollama provider.
pub struct OllamaProvider {
    client: Client,
    config: ProviderConfig,
    base_url: String,
}

impl OllamaProvider {
    pub fn new(config: ProviderConfig) -> Self {
        let base_url = config.endpoint.trim_end_matches('/').to_string();
        Self {
            client: Client::new(),
            config,
            base_url,
        }
    }

    fn api_url(&self, path: &str) -> String {
        format!("{}/api/{}", self.base_url, path.trim_start_matches('/'))
    }
}

#[async_trait]
impl AIProvider for OllamaProvider {
    fn provider_type(&self) -> ProviderType {
        ProviderType::Ollama
    }

    fn model(&self) -> &str {
        &self.config.model
    }

    fn is_available(&self) -> bool {
        true // Would check actual availability
    }

    async fn chat_completion(
        &self,
        messages: Vec<ChatMessage>,
        temperature: f32,
    ) -> Result<String, CoreError> {
        let request = ChatCompletionRequest {
            messages,
            model: self.config.model.clone(),
            temperature: Some(temperature),
            max_tokens: Some(self.config.max_tokens),
            top_p: Some(self.config.top_p),
            ..Default::default()
        };

        let response = self.chat_completion_full(request).await?;
        Ok(response.choices.first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default())
    }

    async fn chat_completion_full(
        &self,
        request: ChatCompletionRequest,
    ) -> Result<ChatCompletionResponse, CoreError> {
        let url = self.api_url("chat");
        let body = serde_json::json!({
            "model": request.model,
            "messages": request.messages,
            "temperature": request.temperature,
            "max_tokens": request.max_tokens,
            "top_p": request.top_p,
            "stream": false,
        });

        let response = self.client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| CoreError::LlmProviderError {
                provider: "Ollama".to_string(),
                error: e.to_string(),
            })?;

        if !response.status().is_success() {
            let error = response.text().await.unwrap_or_default();
            return Err(CoreError::LlmProviderError {
                provider: "Ollama".to_string(),
                error: format!("API error: {}", error),
            });
        }

        let ollama_response: OllamaChatResponse = response.json().await
            .map_err(|e| CoreError::LlmProviderError {
                provider: "Ollama".to_string(),
                error: format!("Failed to parse response: {}", e),
            })?;

        // Convert Ollama response to standard format
        Ok(ChatCompletionResponse {
            id: ollama_response.id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            object: "chat.completion".to_string(),
            created: chrono::Utc::now().timestamp() as u64,
            model: ollama_response.model,
            choices: vec![Choice {
                index: 0,
                message: ChatMessage {
                    role: Role::Assistant,
                    content: ollama_response.message.content,
                    name: None,
                },
                finish_reason: ollama_response.done_reason.unwrap_or_else(|| "stop".to_string()),
            }],
            usage: Usage {
                prompt_tokens: ollama_response.prompt_eval_count.unwrap_or(0),
                completion_tokens: ollama_response.eval_count.unwrap_or(0),
                total_tokens: ollama_response.prompt_eval_count.unwrap_or(0) + ollama_response.eval_count.unwrap_or(0),
            },
        })
    }

    async fn list_models(&self) -> Result<Vec<String>, CoreError> {
        let url = self.api_url("tags");
        let response = self.client.get(&url).send().await
            .map_err(|e| CoreError::LlmProviderError {
                provider: "Ollama".to_string(),
                error: e.to_string(),
            })?;

        let models: OllamaModelsResponse = response.json().await
            .map_err(|e| CoreError::LlmProviderError {
                provider: "Ollama".to_string(),
                error: format!("Failed to parse models: {}", e),
            })?;

        Ok(models.models.into_iter().map(|m| m.name).collect())
    }

    async fn health_check(&self) -> Result<bool, CoreError> {
        let url = self.api_url("tags");
        match self.client.get(&url).send().await {
            Ok(response) => Ok(response.status().is_success()),
            Err(_) => Ok(false),
        }
    }
}

/// Ollama chat request.
#[derive(Serialize)]
struct OllamaChatRequest {
    model: String,
    messages: Vec<OllamaMessage>,
    stream: bool,
    options: OllamaOptions,
}

/// Ollama message.
#[derive(Serialize)]
struct OllamaMessage {
    role: String,
    content: String,
}

/// Ollama options.
#[derive(Serialize)]
struct OllamaOptions {
    temperature: f32,
    num_predict: u32,
    top_p: f32,
}

/// Ollama chat response.
#[derive(Deserialize)]
struct OllamaChatResponse {
    model: String,
    created_at: String,
    message: OllamaMessage,
    done: bool,
    done_reason: Option<String>,
    prompt_eval_count: Option<u32>,
    eval_count: Option<u32>,
    id: Option<String>,
}

/// Ollama message.
#[derive(Deserialize)]
struct OllamaMessage {
    role: String,
    content: String,
}

/// Ollama models response.
#[derive(Deserialize)]
struct OllamaModelsResponse {
    models: Vec<OllamaModel>,
}

/// Ollama model.
#[derive(Deserialize)]
struct OllamaModel {
    name: String,
    size: u64,
    digest: String,
    details: OllamaModelDetails,
}

/// Ollama model details.
#[derive(Deserialize)]
struct OllamaModelDetails {
    format: String,
    family: String,
    families: Vec<String>,
    parameter_size: String,
    quantization_level: String,
}