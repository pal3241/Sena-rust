//! Policy rules and conditions.

use sena_core::identity::*;
use sena_core::capability::Capability;
use serde::{Deserialize, Serialize};

/// Policy rule.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRule {
    pub rule_id: String,
    pub condition: PolicyCondition,
    pub action: PolicyAction,
    pub priority: i32,
    pub description: String,
}

/// Policy condition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PolicyCondition {
    Always,
    Never,
    HealthBelow(f32),
    HungerBelow(f32),
    InCombat,
    HasCapability(Capability),
    InGroup(GroupId),
    TaskActive(TaskId),
    Custom(String),
}

/// Policy action.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PolicyAction {
    Allow,
    Deny,
    RequireApproval,
    Defer,
    Log,
    Modify(serde_json::Value),
}

/// Policy type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyType {
    Safety,
    Behavior,
    Resource,
    Communication,
    Learning,
    Combat,
    Custom,
}

/// Built-in policy rules.
pub mod builtin {
    use super::*;

    /// Create safety policies.
    pub fn safety_policies() -> Vec<PolicyRule> {
        vec![
            PolicyRule {
                rule_id: "safety_critical_health".to_string(),
                condition: PolicyCondition::HealthBelow(0.3),
                action: PolicyAction::Deny,
                priority: 100,
                description: "Deny non-survival actions when health is critical".to_string(),
            },
            PolicyRule {
                rule_id: "safety_critical_hunger".to_string(),
                condition: PolicyCondition::HungerBelow(0.3),
                action: PolicyAction::Deny,
                priority: 90,
                description: "Deny non-food actions when hunger is critical".to_string(),
            },
            PolicyRule {
                rule_id: "safety_in_combat".to_string(),
                condition: PolicyCondition::InCombat,
                action: PolicyAction::RequireApproval,
                priority: 80,
                description: "Require approval for non-combat actions during combat".to_string(),
            },
        ]
    }

    /// Create behavior policies.
    pub fn behavior_policies() -> Vec<PolicyRule> {
        vec![
            PolicyRule {
                rule_id: "behavior_no_griefing".to_string(),
                condition: PolicyCondition::Custom("action_destroys_player_structure".to_string()),
                action: PolicyAction::Deny,
                priority: 95,
                description: "Prevent destruction of player structures".to_string(),
            },
            PolicyRule {
                rule_id: "behavior_no_pvp".to_string(),
                condition: PolicyCondition::Custom("target_is_player".to_string()),
                action: PolicyAction::Deny,
                priority: 95,
                description: "Prevent PvP unless explicitly authorized".to_string(),
            },
        ]
    }

    /// Create resource policies.
    pub fn resource_policies() -> Vec<PolicyRule> {
        vec![
            PolicyRule {
                rule_id: "resource_inventory_full".to_string(),
                condition: PolicyCondition::Custom("inventory_full".to_string()),
                action: PolicyAction::Modify(serde_json::json!({"action": "deposit_items"})),
                priority: 70,
                description: "Auto-deposit when inventory full".to_string(),
            },
        ]
    }

    /// Create communication policies.
    pub fn communication_policies() -> Vec<PolicyRule> {
        vec![
            PolicyRule {
                rule_id: "comm_no_spam".to_string(),
                condition: PolicyCondition::Custom("chat_rate_exceeded".to_string()),
                action: PolicyAction::Deny,
                priority: 60,
                description: "Prevent chat spam".to_string(),
            },
        ]
    }

    /// Create learning policies.
    pub fn learning_policies() -> Vec<PolicyRule> {
        vec![
            PolicyRule {
                rule_id: "learning_no_external_trust".to_string(),
                condition: PolicyCondition::Custom("source_is_external_player".to_string()),
                action: PolicyAction::RequireApproval,
                priority: 50,
                description: "Require approval for external player information".to_string(),
            },
        ]
    }

    /// Create combat policies.
    pub fn combat_policies() -> Vec<PolicyRule> {
        vec![
            PolicyRule {
                rule_id: "combat_require_weapon".to_string(),
                condition: PolicyCondition::HasCapability(Capability::MeleeCombat),
                action: PolicyAction::Allow,
                priority: 40,
                description: "Allow combat if has weapon capability".to_string(),
            },
            PolicyRule {
                rule_id: "combat_no_unarmed".to_string(),
                condition: PolicyCondition::Custom("action_is_attack && !has_weapon".to_string()),
                action: PolicyAction::Deny,
                priority: 85,
                description: "Deny combat without weapon".to_string(),
            },
        ]
    }

    /// Get all built-in policies grouped by type.
    pub fn all_policies() -> HashMap<PolicyType, Vec<PolicyRule>> {
        let mut map = HashMap::new();
        map.insert(PolicyType::Safety, safety_policies());
        map.insert(PolicyType::Behavior, behavior_policies());
        map.insert(PolicyType::Resource, resource_policies());
        map.insert(PolicyType::Communication, communication_policies());
        map.insert(PolicyType::Learning, learning_policies());
        map.insert(PolicyType::Combat, combat_policies());
        map
    }
}

use std::collections::HashMap;