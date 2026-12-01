//! Threat profiles for mobs and entities.

use std::collections::HashMap;
use sena_core::state::ThreatLevel;

/// Mob threat profile.
#[derive(Debug, Clone)]
pub struct MobThreatProfile {
    pub base_threat: ThreatLevel,
    pub attack_range: f64,
    pub movement_speed: f64,
    pub attack_damage: f32,
    pub special_abilities: Vec<String>,
    pub biome_spawns: Vec<String>,
    pub light_level_spawn: (u8, u8), // min, max
}

/// Threat profile registry.
pub struct ThreatProfileRegistry {
    profiles: HashMap<String, MobThreatProfile>,
}

impl ThreatProfileRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            profiles: HashMap::new(),
        };
        registry.register_default_profiles();
        registry
    }

    fn register_default_profiles(&mut self) {
        // Overworld hostile mobs
        self.register("zombie", MobThreatProfile {
            base_threat: ThreatLevel::Moderate,
            attack_range: 2.0,
            movement_speed: 2.3,
            attack_damage: 3.0,
            special_abilities: vec!["can_break_doors".to_string(), "converts_to_drowned".to_string()],
            biome_spawns: vec!["plains".to_string(), "forest".to_string(), "desert".to_string()],
            light_level_spawn: (0, 7),
        });

        self.register("skeleton", MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 16.0,
            movement_speed: 2.5,
            attack_damage: 4.0,
            special_abilities: vec!["ranged".to_string(), "burns_in_daylight".to_string(), "strafe".to_string()],
            biome_spawns: vec!["plains".to_string(), "forest".to_string(), "taiga".to_string()],
            light_level_spawn: (0, 7),
        });

        self.register("creeper", MobThreatProfile {
            base_threat: ThreatLevel::Critical,
            attack_range: 3.0,
            movement_speed: 2.0,
            attack_damage: 49.0,
            special_abilities: vec!["explode".to_string(), "charged_explosion".to_string(), "silent_approach".to_string()],
            biome_spawns: vec!["plains".to_string(), "forest".to_string(), "desert".to_string(), "taiga".to_string()],
            light_level_spawn: (0, 7),
        });

        self.register("spider", MobThreatProfile {
            base_threat: ThreatLevel::Moderate,
            attack_range: 2.0,
            movement_speed: 2.6,
            attack_damage: 3.0,
            special_abilities: vec!["climb".to_string(), "pounce".to_string(), "fits_1x2".to_string()],
            biome_spawns: vec!["plains".to_string(), "forest".to_string(), "swamp".to_string()],
            light_level_spawn: (0, 7),
        });

        self.register("enderman", MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 3.0,
            movement_speed: 2.5,
            attack_damage: 7.0,
            special_abilities: vec!["teleport".to_string(), "aggro_on_look".to_string(), "pickup_blocks".to_string()],
            biome_spawns: vec!["end".to_string(), "warped_forest".to_string()],
            light_level_spawn: (0, 7),
        });

        self.register("witch", MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 10.0,
            movement_speed: 2.5,
            attack_damage: 6.0,
            special_abilities: vec!["ranged".to_string(), "potions".to_string(), "drinks_potions".to_string()],
            biome_spawns: vec!["swamp".to_string(), "hut".to_string()],
            light_level_spawn: (0, 7),
        });

        // Nether hostile mobs
        self.register("blaze", MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 16.0,
            movement_speed: 2.3,
            attack_damage: 6.0,
            special_abilities: vec!["ranged".to_string(), "fire".to_string(), "fly".to_string(), "fire_immunity".to_string()],
            biome_spawns: vec!["nether_fortress".to_string()],
            light_level_spawn: (0, 15),
        });

        self.register("ghast", MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 64.0,
            movement_speed: 1.5,
            attack_damage: 15.0,
            special_abilities: vec!["ranged".to_string(), "fly".to_string(), "explosive".to_string(), "large".to_string()],
            biome_spawns: vec!["nether_wastes".to_string(), "soul_sand_valley".to_string(), "basalt_deltas".to_string()],
            light_level_spawn: (0, 15),
        });

        self.register("piglin", MobThreatProfile {
            base_threat: ThreatLevel::Moderate,
            attack_range: 8.0,
            movement_speed: 2.5,
            attack_damage: 5.0,
            special_abilities: vec!["barter".to_string(), "aggro_on_gold".to_string(), "aggro_on_chest".to_string()],
            biome_spawns: vec!["nether_wastes".to_string(), "crimson_forest".to_string()],
            light_level_spawn: (0, 15),
        });

        self.register("hoglin", MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 2.5,
            movement_speed: 3.0,
            attack_damage: 8.0,
            special_abilities: vec!["flinch".to_string(), "pack_aggro".to_string(), "spawns_zombified".to_string()],
            biome_spawns: vec!["crimson_forest".to_string()],
            light_level_spawn: (0, 15),
        });

        self.register("wither_skeleton", MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 2.5,
            movement_speed: 2.5,
            attack_damage: 10.0,
            special_abilities: vec!["wither_effect".to_string(), "stone_sword".to_string()],
            biome_spawns: vec!["nether_fortress".to_string()],
            light_level_spawn: (0, 7),
        });

        // End mobs
        self.register("ender_dragon", MobThreatProfile {
            base_threat: ThreatLevel::Critical,
            attack_range: 20.0,
            movement_speed: 5.0,
            attack_damage: 15.0,
            special_abilities: vec!["fly".to_string(), "breath".to_string(), "charge".to_string(), "heal".to_string()],
            biome_spawns: vec!["end".to_string()],
            light_level_spawn: (0, 15),
        });

        self.register("shulker", MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 16.0,
            movement_speed: 0.0,
            attack_damage: 4.0,
            special_abilities: vec!["teleport_bullet".to_string(), "levitation".to_string(), "shield".to_string()],
            biome_spawns: vec!["end_city".to_string()],
            light_level_spawn: (0, 15),
        });

        // Deep dark
        self.register("warden", MobThreatProfile {
            base_threat: ThreatLevel::Critical,
            attack_range: 20.0,
            movement_speed: 3.0,
            attack_damage: 30.0,
            special_abilities: vec!["sonic_boom".to_string(), "darkness".to_string(), "smell".to_string(), "vibration_sense".to_string()],
            biome_spawns: vec!["deep_dark".to_string()],
            light_level_spawn: (0, 0),
        });

        // Neutral mobs (can become hostile)
        self.register("iron_golem", MobThreatProfile {
            base_threat: ThreatLevel::High,
            attack_range: 3.0,
            movement_speed: 2.0,
            attack_damage: 15.0,
            special_abilities: vec!["knockback".to_string(), "villager_protection".to_string()],
            biome_spawns: vec!["village".to_string()],
            light_level_spawn: (0, 15),
        });

        self.register("wolf", MobThreatProfile {
            base_threat: ThreatLevel::Moderate,
            attack_range: 2.0,
            movement_speed: 3.0,
            attack_damage: 4.0,
            special_abilities: vec!["pack_aggro".to_string(), "tameable".to_string()],
            biome_spawns: vec!["taiga".to_string(), "forest".to_string()],
            light_level_spawn: (7, 15),
        });

        self.register("polar_bear", MobThreatProfile {
            base_threat: ThreatLevel::Moderate,
            attack_range: 2.5,
            movement_speed: 2.5,
            attack_damage: 6.0,
            special_abilities: vec!["cub_protection".to_string(), "swim".to_string()],
            biome_spawns: vec!["snowy_tundra".to_string(), "ice_spikes".to_string()],
            light_level_spawn: (7, 15),
        });

        self.register("bee", MobThreatProfile {
            base_threat: ThreatLevel::Low,
            attack_range: 2.0,
            movement_speed: 3.0,
            attack_damage: 2.0,
            special_abilities: vec!["poison".to_string(), "swarm".to_string(), "dies_after_sting".to_string()],
            biome_spawns: vec!["plains".to_string(), "flower_forest".to_string()],
            light_level_spawn: (7, 15),
        });
    }

    pub fn register(&mut self, mob_type: &str, profile: MobThreatProfile) {
        self.profiles.insert(mob_type.to_string(), profile);
    }

    pub fn get_profile(&self, mob_type: &str) -> Option<&MobThreatProfile> {
        self.profiles.get(mob_type)
    }

    pub fn get_all_profiles(&self) -> Vec<(&String, &MobThreatProfile)> {
        self.profiles.iter().collect()
    }
}

impl Default for ThreatProfileRegistry {
    fn default() -> Self {
        Self::new()
    }
}

use std::collections::HashMap;