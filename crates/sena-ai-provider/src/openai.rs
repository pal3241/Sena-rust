//! OpenAI provider implementation.

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sena_core::error::CoreError;
use crate::traits::*;

/// OpenAI provider.
pub struct OpenAIProvider {
    client: Client,
    config: ProviderConfig,
    base_url: String,
}

impl OpenAIProvider {
    pub fn new(config: ProviderConfig) -> Self {
        let base_url = config.endpoint.trim_end_matches('/').to_string();
        let mut headers = reqwest::header::HeaderMap::new();
        if let Some(api_key) = &config.api_key {
            headers.insert(
                reqwest::header::AUTHORIZATION,
                format!("Bearer {}", api_key).parse().unwrap(),
            );
        }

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
impl AIProvider for OpenAIProvider {
    fn provider_type(&self) -> ProviderType {
        ProviderType::OpenAI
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
        let url = self.api_url("chat/completions");

        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| CoreError::LlmProviderError {
                provider: "OpenAI".to_string(),
                error: e.to_string(),
            })?;

        if !response.status().is_success() {
            let error = response.text().await.unwrap_or_default();
            return Err(CoreError::LlmProviderError {
                provider: "OpenAI".to_string(),
                error: format!("API error: {}", error),
            });
        }

        let openai_response: OpenAIChatResponse = response.json().await
            .map_err(|e| CoreError::LlmProviderError {
                provider: "OpenAI".to_string(),
                error: format!("Failed to parse response: {}", e),
            })?;

        Ok(openai_response)
    }

    async fn list_models(&self) -> Result<Vec<String>, CoreError> {
        let url = self.api_url("models");
        let response = self.client.get(&url).send().await
            .map_err(|e| CoreError::LlmProviderError {
                provider: "OpenAI".to_string(),
                error: e.to_string(),
            })?;

        let models: OpenAIModelsResponse = response.json().await
            .map_err(|e| CoreError::LlmProviderError {
                provider: "OpenAI".to_string(),
                error: format!("Failed to parse models: {}", e),
            })?;

        Ok(models.data.into_iter().map(|m| m.id).collect())
    }

    async fn health_check(&self) -> Result<bool, CoreError> {
        let url = self.api_url("models");
        match self.client.get(&url).send().await {
            Ok(response) => Ok(response.status().is_success()),
            Err(_) => Ok(false),
        }
    }
}

/// OpenAI chat response.
#[derive(Deserialize)]
struct OpenAIChatResponse {
    id: String,
    object: String,
    created: u64,
    model: String,
    choices: Vec<OpenAIChoice>,
    usage: OpenAIUsage,
}

/// OpenAI choice.
#[derive(Deserialize)]
struct OpenAIChoice {
    index: u32,
    message: ChatMessage,
    finish_reason: String,
}

/// OpenAI usage.
#[derive(Deserialize)]
struct OpenAIUsage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

/// OpenAI models response.
#[derive(Deserialize)]
struct OpenAIModelsResponse {
    data: Vec<OpenAIModel>,
}

/// OpenAI model.
#[derive(Deserialize)]
struct OpenAIModel {
    id: String,
    object: String,
    created: u64,
    owned_by: String,
}