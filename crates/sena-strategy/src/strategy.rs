//! Strategy management.

use sena_core::identity::{StrategyId, GroupId, AgentId};
use sena_core::capability::Capability;
use sena_core::event::ItemIdentifier;
use sena_core::state::{StrategyEntry, RiskLevel, StrategyValidationStatus};
use sena_core::error::CoreError;

/// Strategy manager.
pub struct StrategyManager {
    strategies: std::collections::HashMap<StrategyId, StrategyEntry>,
    group_strategies: std::collections::HashMap<GroupId, Vec<StrategyId>>,
    agent_strategies: std::collections::HashMap<AgentId, Vec<StrategyId>>,
}

impl StrategyManager {
    pub fn new() -> Self {
        Self {
            strategies: std::collections::HashMap::new(),
            group_strategies: std::collections::HashMap::new(),
            agent_strategies: std::collections::HashMap::new(),
        }
    }

    /// Register a new strategy.
    pub fn register(&mut self, strategy: StrategyEntry) -> Result<(), CoreError> {
        if self.strategies.contains_key(&strategy.strategy_id) {
            return Err(CoreError::InvalidInput {
                field: "strategy_id".to_string(),
                reason: "Strategy already registered".to_string(),
            });
        }

        let strategy_id = strategy.strategy_id;
        self.strategies.insert(strategy_id, strategy);
        Ok(())
    }

    /// Get strategy.
    pub fn get(&self, strategy_id: &StrategyId) -> Option<&StrategyEntry> {
        self.strategies.get(strategy_id)
    }

    /// Update strategy.
    pub fn update(&mut self, strategy: StrategyEntry) -> Result<(), CoreError> {
        if !self.strategies.contains_key(&strategy.strategy_id) {
            return Err(CoreError::InvalidInput {
                field: "strategy_id".to_string(),
                reason: "Strategy not found".to_string(),
            });
        }

        let mut existing = self.strategies.get_mut(&strategy.strategy_id).unwrap();
        existing.description = strategy.description;
        existing.conditions = strategy.conditions;
        existing.required_capabilities = strategy.required_capabilities;
        existing.required_resources = strategy.required_resources;
        existing.expected_outcome = strategy.expected_outcome;
        existing.failure_conditions = strategy.failure_conditions;
        existing.risk_level = strategy.risk_level;
        existing.confidence = strategy.confidence;
        existing.validation_status = strategy.validation_status;
        existing.version += 1;
        existing.updated_at = chrono::Utc::now();

        Ok(())
    }

    /// Delete strategy.
    pub fn delete(&mut self, strategy_id: &StrategyId) -> Result<(), CoreError> {
        if let Some(strategy) = self.strategies.remove(strategy_id) {
            // Remove from group/agent mappings
            for group_id in &strategy.target_groups {
                if let Some(list) = self.group_strategies.get_mut(group_id) {
                    list.retain(|id| id != strategy_id);
                }
            }
            Ok(())
        } else {
            Err(CoreError::InvalidInput {
                field: "strategy_id".to_string(),
                reason: "Strategy not found".to_string(),
            })
        }
    }

    /// Assign strategy to group.
    pub fn assign_to_group(&mut self, strategy_id: &StrategyId, group_id: GroupId) -> Result<(), CoreError> {
        if !self.strategies.contains_key(strategy_id) {
            return Err(CoreError::InvalidInput {
                field: "strategy_id".to_string(),
                reason: "Strategy not found".to_string(),
            });
        }

        self.group_strategies.entry(group_id).or_default().push(*strategy_id);
        Ok(())
    }

    /// Assign strategy to agent.
    pub fn assign_to_agent(&mut self, strategy_id: &StrategyId, agent_id: AgentId) -> Result<(), CoreError> {
        if !self.strategies.contains_key(strategy_id) {
            return Err(CoreError::InvalidInput {
                field: "strategy_id".to_string(),
                reason: "Strategy not found".to_string(),
            });
        }

        self.agent_strategies.entry(agent_id).or_default().push(*strategy_id);
        Ok(())
    }

    /// Get strategies for group.
    pub fn get_group_strategies(&self, group_id: &GroupId) -> Vec<&StrategyEntry> {
        self.group_strategies.get(group_id)
            .map(|ids| ids.iter().filter_map(|id| self.strategies.get(id)).collect())
            .unwrap_or_default()
    }

    /// Get strategies for agent.
    pub fn get_agent_strategies(&self, agent_id: &AgentId) -> Vec<&StrategyEntry> {
        self.agent_strategies.get(agent_id)
            .map(|ids| ids.iter().filter_map(|id| self.strategies.get(id)).collect())
            .unwrap_or_default()
    }

    /// Find strategies by capability.
    pub fn find_by_capability(&self, capability: &Capability) -> Vec<&StrategyEntry> {
        self.strategies.values()
            .filter(|s| s.required_capabilities.contains(capability))
            .collect()
    }

    /// Find strategies by risk level.
    pub fn find_by_risk(&self, max_risk: sena_core::state::RiskLevel) -> Vec<&StrategyEntry> {
        self.strategies.values()
            .filter(|s| s.risk_level <= max_risk)
            .collect()
    }

    /// Get validated strategies.
    pub fn get_validated(&self) -> Vec<&StrategyEntry> {
        self.strategies.values()
            .filter(|s| s.validation_status == sena_core::state::StrategyValidationStatus::Validated || 
                          s.validation_status == sena_core::state::StrategyValidationStatus::Approved)
            .collect()
    }
}

impl Default for StrategyManager {
    fn default() -> Self {
        Self::new()
    }
}