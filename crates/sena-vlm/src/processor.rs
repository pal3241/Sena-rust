//! VLM processor for visual analysis.

use std::sync::Arc;
use sena_core::identity::AgentId;
use sena_core::error::CoreError;
use sena_ai_provider::{AIProvider, ProviderManager, ProviderType, ChatMessage, Role};
use sena_observability::ComponentLogger;
use crate::analysis::{VisualObservation, VisualAnalysisConfig};

/// VLM processor for visual intelligence.
pub struct VLMProcessor {
    provider_manager: Arc<ProviderManager>,
    config: VLMConfig,
    logger: ComponentLogger,
}

/// VLM configuration.
#[derive(Debug, Clone)]
pub struct VLMConfig {
    pub default_provider: ProviderType,
    pub max_image_size: usize,
    pub timeout_secs: u64,
    pub temperature: f32,
    pub analysis_config: VisualAnalysisConfig,
}

impl Default for VLMConfig {
    fn default() -> Self {
        Self {
            default_provider: ProviderType::Ollama,
            max_image_size: 1024 * 1024, // 1MB
            timeout_secs: 30,
            temperature: 0.2,
            analysis_config: VisualAnalysisConfig::default(),
        }
    }
}

impl VLMProcessor {
    pub fn new(
        provider_manager: Arc<ProviderManager>,
        config: VLMConfig,
    ) -> Self {
        Self {
            provider_manager,
            config,
            logger: ComponentLogger::new("vlm-processor"),
        }
    }

    /// Analyze visual input.
    pub async fn analyze(
        &self,
        agent_id: AgentId,
        image_data: &[u8],
    ) -> Result<VisualObservation, CoreError> {
        self.logger.debug("Analyzing visual input", &[
            ("agent_id", &agent_id.to_string()),
            ("image_size", &image_data.len().to_string()),
        ]);

        // Validate image size
        if image_data.len() > self.config.max_image_size {
            return Err(CoreError::InvalidInput {
                field: "image_size".to_string(),
                reason: format!("Image size {} bytes exceeds maximum {}", image_data.len(), self.config.max_image_size),
            });
        }

        // Encode image to base64
        let image_b64 = base64::encode(image_data);

        // Create analysis prompt
        let prompt = self.build_analysis_prompt(&self.config.analysis_config);

        let provider = self.provider_manager.get_provider(self.config.default_provider)
            .ok_or(CoreError::LlmProviderUnavailable {
                provider: format!("{:?}", self.config.default_provider),
            })?;

        let messages = vec![
            ChatMessage {
                role: Role::System,
                content: self.system_prompt(),
            },
            ChatMessage {
                role: Role::User,
                content: format!(
                    "{} Image: data:image/png;base64,{}",
                    prompt, image_b64
                ),
            },
        ];

        let response = tokio::time::timeout(
            std::time::Duration::from_secs(self.config.timeout_secs),
            provider.chat_completion(messages, self.config.temperature),
        ).await;

        match response {
            Ok(Ok(content)) => {
                self.parse_observation(&content)
            }
            Ok(Err(e)) => Err(CoreError::LlmProviderError {
                provider: format!("{:?}", self.config.default_provider),
                error: e.to_string(),
            }),
            Err(_) => Err(CoreError::LlmTimeout {
                provider: format!("{:?}", self.config.default_provider),
            }),
        }
    }

    /// Build analysis prompt.
    fn build_analysis_prompt(&self, config: &VisualAnalysisConfig) -> String {
        let mut prompt = String::from("Analyze this Minecraft screenshot and provide structured observations.\n\n");

        if config.detect_mobs {
            prompt.push_str("- Detect and identify any mobs (hostile, neutral, passive)\n");
        }
        if config.detect_blocks {
            prompt.push_str("- Identify notable blocks (ores, chests, structures, hazards)\n");
        }
        if config.detect_players {
            prompt.push_str("- Detect any players and their actions\n");
        }
        if config.detect_hazards {
            prompt.push_str("- Identify hazards (lava, fire, fall damage, suffocation)\n");
        }
        if config.detect_structures {
            prompt.push_str("- Identify structures (villages, temples, strongholds, etc.)\n");
        }

        prompt.push_str("\nReturn JSON format:\n");
        prompt.push_str(r#"{
  "observation": "string",
  "confidence": 0.0-1.0,
  "evidence": "string",
  "mobs": [],
  "blocks": [],
  "players": [],
  "hazards": [],
  "structures": []
}"#);

        prompt
    }

    /// System prompt for VLM.
    fn system_prompt(&self) -> String {
        r#"You are a visual analyzer for a Minecraft agent. Analyze screenshots and provide accurate, structured observations. Focus on actionable information for agent decision-making. Only output valid JSON."#.to_string()
    }

    /// Parse observation from VLM response.
    fn parse_observation(&self, response: &str) -> Result<VisualObservation, CoreError> {
        let json_start = response.find('{').ok_or_else(|| CoreError::LlmResponseInvalid {
            reason: "No JSON found in VLM response".to_string(),
        })?;
        let json_str = &response[json_start..];

        serde_json::from_str(json_str).map_err(|e| CoreError::LlmResponseInvalid {
            reason: format!("Failed to parse VLM response: {}", e),
        })
    }
}