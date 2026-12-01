//! LLM-based high-level planner.

use std::sync::Arc;
use sena_core::identity::{AgentId, TaskId, Priority};
use sena_core::state::AgentLocalState;
use sena_core::error::CoreError;
use sena_ai_provider::{AIProvider, ProviderManager, ProviderType, ChatMessage, Role};
use sena_observability::ComponentLogger;
use crate::structured::{StructuredPlan, PlanStep, PlanConditions};
use crate::validation::PlanValidator;

/// LLM-based high-level planner.
pub struct LLMPlanner {
    provider_manager: Arc<ProviderManager>,
    validator: PlanValidator,
    config: PlannerConfig,
    logger: ComponentLogger,
}

/// Planner configuration.
#[derive(Debug, Clone)]
pub struct PlannerConfig {
    pub default_provider: ProviderType,
    pub max_steps: usize,
    pub max_retries: u32,
    pub timeout_secs: u64,
    pub temperature: f32,
    pub require_structured_output: bool,
    pub fallback_enabled: bool,
}

impl Default for PlannerConfig {
    fn default() -> Self {
        Self {
            default_provider: ProviderType::Ollama,
            max_steps: 20,
            max_retries: 2,
            timeout_secs: 60,
            temperature: 0.3,
            require_structured_output: true,
            fallback_enabled: true,
        }
    }
}

impl LLMPlanner {
    pub fn new(
        provider_manager: Arc<ProviderManager>,
        config: PlannerConfig,
    ) -> Self {
        Self {
            provider_manager,
            validator: PlanValidator::new(),
            config,
            logger: ComponentLogger::new("llm-planner"),
        }
    }

    /// Create a high-level plan for a goal.
    pub async fn create_plan(
        &self,
        agent_id: AgentId,
        goal: &str,
    ) -> Result<StructuredPlan, CoreError> {
        self.logger.info("Creating plan", &[
            ("agent_id", &agent_id.to_string()),
            ("goal", goal),
        ]);

        let prompt = self.build_planning_prompt(agent_id, goal).await?;

        let mut last_error = None;
        for attempt in 0..=self.config.max_retries {
            let provider = self.provider_manager.get_provider(
                self.config.default_provider
            ).ok_or(CoreError::LlmProviderUnavailable {
                provider: format!("{:?}", self.config.default_provider),
            })?;

            let messages = vec![
                ChatMessage {
                    role: Role::System,
                    content: self.system_prompt(),
                },
                ChatMessage {
                    role: Role::User,
                    content: prompt,
                },
            ];

            let response = tokio::time::timeout(
                std::time::Duration::from_secs(self.config.timeout_secs),
                provider.chat_completion(messages, self.config.temperature),
            ).await;

            match response {
                Ok(Ok(content)) => {
                    if self.config.require_structured_output {
                        match self.parse_plan(&content) {
                            Ok(plan) => {
                                if self.validator.validate(&plan).is_ok() {
                                    self.logger.info("Plan created successfully", &[
                                        ("steps", &plan.steps.len().to_string()),
                                    ]);
                                    return Ok(plan);
                                } else {
                                    last_error = Some(CoreError::LlmResponseInvalid {
                                        reason: "Plan validation failed".to_string(),
                                    });
                                }
                            }
                            Err(e) => {
                                last_error = Some(e);
                            }
                    } else {
                        // Return raw plan
                        return Ok(StructuredPlan {
                            goal: goal.to_string(),
                            steps: vec![],
                            conditions: PlanConditions::default(),
                            raw_response: Some(content),
                        });
                    }
                }
                Ok(Err(e)) => {
                    last_error = Some(CoreError::LlmProviderError {
                        provider: format!("{:?}", self.config.default_provider),
                        error: e.to_string(),
                    });
                }
                Err(_) => {
                    last_error = Some(CoreError::LlmTimeout {
                        provider: format!("{:?}", self.config.default_provider),
                    });
                }
            }

            // Try fallback provider if enabled
            if self.config.fallback_enabled && attempt < self.config.max_retries {
                // In real implementation, try fallback providers
            }
        }

        Err(last_error.unwrap_or_else(|| CoreError::LlmResponseInvalid {
            reason: "Max retries exceeded".to_string(),
        }))
    }

    /// Build planning prompt.
    async fn build_planning_prompt(&self, agent_id: AgentId, goal: &str) -> Result<String, CoreError> {
        Ok(format!(
            r#"You are a Minecraft agent planner. Create a structured plan to achieve the goal.

Agent: {}
Goal: {}

Available actions:
- move_to: Move to coordinates
- mine_block: Mine a block at coordinates
- chop_tree: Chop down a tree
- dig: Dig blocks (dirt, sand, gravel)
- gather_plants: Gather plants/flowers
- craft_item: Craft an item (requires crafting table)
- smelt_item: Smelt items (requires furnace)
- eat_food: Eat food to restore hunger
- heal: Use healing items
- attack_entity: Attack a hostile entity
- retreat: Move away from danger
- find_shelter: Find or build shelter
- deposit_items: Deposit items in chest
- send_chat: Send chat message

Requirements:
1. Return valid JSON only
2. Include conditions for each step
3. Maximum {} steps
4. Consider agent safety (health, hunger, threats)

Format:
{{
  "goal": "string",
  "steps": [
    {{
      "action": "string",
      "parameters": {{}},
      "preconditions": ["string"],
      "expected_outcome": "string"
    }}
  ],
  "conditions": {{
    "minimum_health": float,
    "minimum_hunger": float,
    "required_items": ["string"]
  }}
}}"#,
            agent_id,
            goal,
            self.config.max_steps
        ))
    }

    /// System prompt for planner.
    fn system_prompt(&self) -> String {
        r#"You are a strategic planner for a Minecraft agent. Create safe, efficient plans that prioritize agent survival. Only output valid JSON."#.to_string()
    }

    /// Parse plan from LLM response.
    fn parse_plan(&self, response: &str) -> Result<StructuredPlan, CoreError> {
        // Extract JSON from response
        let json_start = response.find('{').ok_or_else(|| CoreError::LlmResponseInvalid {
            reason: "No JSON found in response".to_string(),
        })?;
        let json_str = &response[json_start..];
        
        serde_json::from_str(json_str).map_err(|e| CoreError::LlmResponseInvalid {
            reason: format!("Failed to parse plan JSON: {}", e),
        })
    }
}