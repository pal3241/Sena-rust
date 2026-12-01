//! Action validator for checking action validity.

use std::collections::HashMap;
use sena_core::identity::*;
use sena_core::capability::Capability;
use sena_core::state::AgentLocalState;

/// Action validator.
pub struct ActionValidator {
    capability_requirements: HashMap<String, Vec<Capability>>,
    preconditions: HashMap<String, Vec<String>>,
}

impl ActionValidator {
    pub fn new() -> Self {
        let mut requirements = HashMap::new();
        let mut preconditions = HashMap::new();

        // Movement actions
        requirements.insert("move".to_string(), vec![Capability::Walk, Capability::Pathfind]);
        preconditions.insert("move".to_string(), vec!["alive".to_string(), "on_ground".to_string()]);

        requirements.insert("sprint".to_string(), vec![Capability::Sprint]);
        preconditions.insert("sprint".to_string(), vec!["alive".to_string(), "hunger_above_6".to_string()]);

        requirements.insert("jump".to_string(), vec![Capability::Walk]);
        preconditions.insert("jump".to_string(), vec!["alive".to_string(), "on_ground".to_string()]);

        requirements.insert("swim".to_string(), vec![Capability::Swim]);
        preconditions.insert("swim".to_string(), vec!["alive".to_string(), "in_water".to_string()]);

        requirements.insert("fly".to_string(), vec![Capability::Fly]);
        preconditions.insert("fly".to_string(), vec!["alive".to_string(), "creative_mode".to_string()]);

        // Mining actions
        requirements.insert("mine_block".to_string(), vec![Capability::MineStone]);
        preconditions.insert("mine_block".to_string(), vec!["alive".to_string(), "has_pickaxe".to_string(), "target_in_range".to_string()]);

        requirements.insert("mine_vein".to_string(), vec![Capability::MineStone, Capability::Pathfind]);
        preconditions.insert("mine_vein".to_string(), vec!["alive".to_string(), "has_pickaxe".to_string(), "inventory_not_full".to_string()]);

        // Gathering actions
        requirements.insert("chop_tree".to_string(), vec![Capability::ChopWood]);
        preconditions.insert("chop_tree".to_string(), vec!["alive".to_string(), "has_axe".to_string(), "inventory_not_full".to_string(), "tree_in_range".to_string()]);

        requirements.insert("dig".to_string(), vec![Capability::DigDirt]);
        preconditions.insert("dig".to_string(), vec!["alive".to_string(), "has_shovel".to_string(), "inventory_not_full".to_string()]);

        requirements.insert("gather_plants".to_string(), vec![Capability::GatherPlants]);
        preconditions.insert("gather_plants".to_string(), vec!["alive".to_string(), "inventory_not_full".to_string(), "plants_in_range".to_string()]);

        requirements.insert("farm_crops".to_string(), vec![Capability::FarmCrops]);
        preconditions.insert("farm_crops".to_string(), vec!["alive".to_string(), "has_hoe".to_string(), "farmland_in_range".to_string()]);

        // Crafting actions
        requirements.insert("craft_item".to_string(), vec![Capability::CraftTools]);
        preconditions.insert("craft_item".to_string(), vec!["alive".to_string(), "near_crafting_table".to_string(), "has_ingredients".to_string()]);

        requirements.insert("smelt_item".to_string(), vec![Capability::AutoSmelt]);
        preconditions.insert("smelt_item".to_string(), vec!["alive".to_string(), "near_furnace".to_string(), "has_fuel".to_string(), "has_input".to_string()]);

        requirements.insert("repair_item".to_string(), vec![Capability::RepairItems]);
        preconditions.insert("repair_item".to_string(), vec!["alive".to_string(), "near_anvil".to_string(), "has_damaged_item".to_string(), "has_repair_material".to_string()]);

        // Inventory actions
        requirements.insert("manage_inventory".to_string(), vec![Capability::ManageInventory]);
        preconditions.insert("manage_inventory".to_string(), vec!["alive".to_string()]);

        requirements.insert("deposit_items".to_string(), vec![Capability::ManageInventory, Capability::TransportItems]);
        preconditions.insert("deposit_items".to_string(), vec!["alive".to_string(), "near_chest".to_string(), "inventory_not_empty".to_string()]);

        requirements.insert("withdraw_items".to_string(), vec![Capability::ManageInventory, Capability::TransportItems]);
        preconditions.insert("withdraw_items".to_string(), vec!["alive".to_string(), "near_chest".to_string(), "inventory_not_full".to_string()]);

        // Combat actions
        requirements.insert("attack_entity".to_string(), vec![Capability::MeleeCombat]);
        preconditions.insert("attack_entity".to_string(), vec!["alive".to_string(), "has_weapon".to_string(), "target_in_range".to_string(), "combat_authorized".to_string()]);

        requirements.insert("block_with_shield".to_string(), vec![Capability::BlockWithShield]);
        preconditions.insert("block_with_shield".to_string(), vec!["alive".to_string(), "has_shield".to_string(), "under_attack".to_string()]);

        requirements.insert("retreat".to_string(), vec![Capability::Walk, Capability::Pathfind]);
        preconditions.insert("retreat".to_string(), vec!["alive".to_string(), "threat_detected".to_string()]);

        // Survival actions
        requirements.insert("eat_food".to_string(), vec![Capability::ManageHunger]);
        preconditions.insert("eat_food".to_string(), vec!["alive".to_string(), "hungry".to_string(), "has_food".to_string()]);

        requirements.insert("heal".to_string(), vec![Capability::ManageHealth]);
        preconditions.insert("heal".to_string(), vec!["alive".to_string(), "injured".to_string(), "has_healing".to_string()]);

        requirements.insert("find_shelter".to_string(), vec![Capability::FindShelter, Capability::Pathfind]);
        preconditions.insert("find_shelter".to_string(), vec!["alive".to_string(), "exposed_to_danger".to_string()]);

        // Communication actions
        requirements.insert("send_chat".to_string(), vec![Capability::CommunicateChat]);
        preconditions.insert("send_chat".to_string(), vec!["alive".to_string()]);

        requirements.insert("request_help".to_string(), vec![Capability::CommunicateChat]);
        preconditions.insert("request_help".to_string(), vec!["alive".to_string(), "in_group".to_string()]);

        requirements.insert("offer_help".to_string(), vec![Capability::CommunicateChat]);
        preconditions.insert("offer_help".to_string(), vec!["alive".to_string(), "in_group".to_string()]);

        requirements.insert("request_handoff".to_string(), vec![Capability::CommunicateChat]);
        preconditions.insert("request_handoff".to_string(), vec!["alive".to_string(), "has_active_task".to_string(), "in_group".to_string()]);

        // Task actions
        requirements.insert("wait".to_string(), vec![]);
        preconditions.insert("wait".to_string(), vec![]);

        requirements.insert("follow_path".to_string(), vec![Capability::Pathfind, Capability::Walk]);
        preconditions.insert("follow_path".to_string(), vec!["alive".to_string(), "has_active_path".to_string()]);

        Self {
            capability_requirements: requirements,
            preconditions,
        }
    }

    /// Get required capabilities for an action.
    pub fn get_required_capabilities(&self, action_type: &str) -> Vec<Capability> {
        self.capability_requirements.get(action_type).cloned().unwrap_or_default()
    }

    /// Get preconditions for an action.
    pub fn get_preconditions(&self, action_type: &str) -> Vec<String> {
        self.preconditions.get(action_type).cloned().unwrap_or_default()
    }

    /// Validate action against agent state.
    pub fn validate(&self, action_type: &str, state: &AgentLocalState) -> ValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Check capabilities
        for cap in self.get_required_capabilities(action_type) {
            if !state.capabilities.has(&cap) {
                errors.push(format!("Missing capability: {:?}", cap));
            }
        }

        // Check preconditions
        for precondition in self.get_preconditions(action_type) {
            if !self.check_precondition(state, &precondition) {
                if precondition.starts_with("emergency") || precondition.starts_with("critical") {
                    errors.push(format!("Precondition failed: {}", precondition));
                } else {
                    warnings.push(format!("Precondition not met: {}", precondition));
                }
            }
        }

        ValidationResult {
            valid: errors.is_empty(),
            errors,
            warnings,
        }
    }

    fn check_precondition(&self, state: &AgentLocalState, precondition: &str) -> bool {
        match precondition {
            "alive" => state.is_alive(),
            "on_ground" => state.on_ground,
            "hunger_above_6" => state.hunger > 6.0,
            "in_water" => state.nearby_blocks.iter().any(|b| b.is_liquid),
            "creative_mode" => false, // Would need gamemode check
            "has_pickaxe" => state.capabilities.has(&Capability::MineStone),
            "target_in_range" => true, // Would need target distance check
            "has_axe" => state.capabilities.has(&Capability::ChopWood),
            "inventory_not_full" => !state.inventory.is_full(),
            "tree_in_range" => true,
            "has_shovel" => state.capabilities.has(&Capability::DigDirt),
            "plants_in_range" => true,
            "has_hoe" => state.capabilities.has(&Capability::FarmCrops),
            "farmland_in_range" => true,
            "near_crafting_table" => true,
            "has_ingredients" => true,
            "near_furnace" => true,
            "has_fuel" => true,
            "has_input" => true,
            "near_anvil" => true,
            "has_damaged_item" => true,
            "has_repair_material" => true,
            "near_chest" => true,
            "inventory_not_empty" => !state.inventory.items.is_empty(),
            "inventory_not_full" => !state.inventory.is_full(),
            "has_weapon" => state.capabilities.has(&Capability::MeleeCombat),
            "combat_authorized" => true, // Would check policy
            "has_shield" => state.capabilities.has(&Capability::BlockWithShield),
            "under_attack" => state.threat_level >= sena_core::state::ThreatLevel::Moderate,
            "threat_detected" => state.active_threats.iter().any(|t| t.threat_level >= sena_core::state::ThreatLevel::Moderate),
            "hungry" => state.hunger < state.max_hunger * 0.8,
            "has_food" => true,
            "injured" => state.health < state.max_health * 0.9,
            "has_healing" => true,
            "exposed_to_danger" => state.active_threats.iter().any(|t| t.threat_level >= sena_core::state::ThreatLevel::Low),
            "in_group" => !state.group_memberships.is_empty(),
            "has_active_task" => state.current_task.is_some(),
            "has_active_path" => true,
            _ => true,
        }
    }
}

/// Validation result.
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl ValidationResult {
    pub fn is_valid(&self) -> bool {
        self.valid
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }
}

impl Default for ActionValidator {
    fn default() -> Self {
        Self::new()
    }
}