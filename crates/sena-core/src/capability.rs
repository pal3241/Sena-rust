//! Capability definitions for agents and tasks.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::identity::AgentId;

/// Represents a specific capability an agent can have.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Capability {
    // Movement & Navigation
    Walk,
    Sprint,
    Swim,
    Fly,
    Climb,
    Pathfind,
    NavigateComplex,

    // Mining & Gathering
    MineStone,
    MineIron,
    MineGold,
    MineDiamond,
    MineNetherite,
    MineDeepslate,
    ChopWood,
    DigDirt,
    DigSand,
    GatherPlants,
    FarmCrops,
    ShearSheep,

    // Combat
    MeleeCombat,
    RangedCombat,
    BlockWithShield,
    DodgeAttacks,
    CombatTactics,
    BossCombat,

    // Building & Construction
    PlaceBlocks,
    BuildStructures,
    RedstoneEngineering,
    PistonMechanics,
    DecorativeBuilding,

    // Survival
    ManageHunger,
    ManageHealth,
    CraftTools,
    CraftArmor,
    BrewPotions,
    EnchantItems,
    RepairItems,
    FindShelter,
    AvoidHazards,

    // Inventory & Logistics
    ManageInventory,
    SortChests,
    TransportItems,
    AutoSmelt,
    BulkCraft,

    // Exploration
    ExploreCaves,
    ExploreNether,
    ExploreEnd,
    MapTerrain,
    FindStructures,
    LocateBiomes,

    // Social & Communication
    TradeWithVillagers,
    CommunicateChat,
    FollowPlayer,
    LeadGroup,
    CoordinateTeam,

    // Specialized
    RedstoneDebugging,
    CommandBlockProgramming,
    DataPackDevelopment,
    ModdedContentKnowledge,
    ServerAdministration,

    // Custom capability with name
    Custom(String),
}

impl Capability {
    /// Returns the category this capability belongs to.
    pub fn category(&self) -> CapabilityCategory {
        match self {
            Self::Walk | Self::Sprint | Self::Swim | Self::Fly | Self::Climb | Self::Pathfind | Self::NavigateComplex
                => CapabilityCategory::Movement,
            Self::MineStone | Self::MineIron | Self::MineGold | Self::MineDiamond | Self::MineNetherite
                | Self::MineDeepslate | Self::ChopWood | Self::DigDirt | Self::DigSand | Self::GatherPlants
                | Self::FarmCrops | Self::ShearSheep
                => CapabilityCategory::Gathering,
            Self::MeleeCombat | Self::RangedCombat | Self::BlockWithShield | Self::DodgeAttacks
                | Self::CombatTactics | Self::BossCombat
                => CapabilityCategory::Combat,
            Self::PlaceBlocks | Self::BuildStructures | Self::RedstoneEngineering
                | Self::PistonMechanics | Self::DecorativeBuilding
                => CapabilityCategory::Building,
            Self::ManageHunger | Self::ManageHealth | Self::CraftTools | Self::CraftArmor
                | Self::BrewPotions | Self::EnchantItems | Self::RepairItems | Self::FindShelter
                | Self::AvoidHazards
                => CapabilityCategory::Survival,
            Self::ManageInventory | Self::SortChests | Self::TransportItems | Self::AutoSmelt
                | Self::BulkCraft
                => CapabilityCategory::Logistics,
            Self::ExploreCaves | Self::ExploreNether | Self::ExploreEnd | Self::MapTerrain
                | Self::FindStructures | Self::LocateBiomes
                => CapabilityCategory::Exploration,
            Self::TradeWithVillagers | Self::CommunicateChat | Self::FollowPlayer
                | Self::LeadGroup | Self::CoordinateTeam
                => CapabilityCategory::Social,
            Self::RedstoneDebugging | Self::CommandBlockProgramming | Self::DataPackDevelopment
                | Self::ModdedContentKnowledge | Self::ServerAdministration
                => CapabilityCategory::Specialized,
            Self::Custom(_) => CapabilityCategory::Custom,
        }
    }

    /// Returns a human-readable name for the capability.
    pub fn display_name(&self) -> String {
        match self {
            Self::Custom(name) => name.clone(),
            _ => format!("{:?}", self),
        }
    }

    /// Returns the minimum proficiency level required (0-100).
    pub fn min_proficiency(&self) -> u8 {
        match self {
            Self::Walk | Self::Sprint | Self::Swim | Self::ChopWood | Self::DigDirt | Self::DigSand
                | Self::GatherPlants | Self::ManageHunger | Self::ManageInventory | Self::CommunicateChat
                => 10,
            Self::Pathfind | Self::MineStone | Self::CraftTools | Self::PlaceBlocks | Self::FindShelter
                | Self::FollowPlayer | Self::SortChests | Self::ExploreCaves | Self::MapTerrain
                => 25,
            Self::NavigateComplex | Self::MineIron | Self::ChopWood | Self::MeleeCombat | Self::CraftArmor
                | Self::BuildStructures | Self::TransportItems | Self::ExploreNether | Self::CoordinateTeam
                => 40,
            Self::Fly | Self::MineGold | Self::RangedCombat | Self::RedstoneEngineering | Self::BrewPotions
                | Self::AutoSmelt | Self::ExploreEnd | Self::LeadGroup | Self::TradeWithVillagers
                => 55,
            Self::Climb | Self::MineDiamond | Self::BlockWithShield | Self::PistonMechanics | Self::EnchantItems
                | Self::BulkCraft | Self::FindStructures | Self::FollowPlayer | Self::RedstoneDebugging
                => 70,
            Self::MineNetherite | Self::DodgeAttacks | Self::CombatTactics | Self::DecorativeBuilding
                | Self::RepairItems | Self::LocateBiomes | Self::CommandBlockProgramming
                => 80,
            Self::MineDeepslate | Self::BossCombat | Self::DataPackDevelopment | Self::ModdedContentKnowledge
                | Self::ServerAdministration
                => 90,
            Self::Custom(_) => 50,
        }
    }
}

impl std::fmt::Display for Capability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

/// Capability category for grouping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CapabilityCategory {
    Movement,
    Gathering,
    Combat,
    Building,
    Survival,
    Logistics,
    Exploration,
    Social,
    Specialized,
    Custom,
}

/// Proficiency level for a capability (0-100).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Proficiency(u8);

impl Proficiency {
    pub const MIN: u8 = 0;
    pub const MAX: u8 = 100;

    pub fn new(value: u8) -> Self {
        Self(value.min(Self::MAX))
    }

    pub fn value(&self) -> u8 {
        self.0
    }

    pub fn as_f32(&self) -> f32 {
        self.0 as f32 / 100.0
    }
}

impl Default for Proficiency {
    fn default() -> Self {
        Self(0)
    }
}

impl std::fmt::Display for Proficiency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}%", self.0)
    }
}

/// Agent capability profile - maps capabilities to proficiency levels.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CapabilityProfile {
    capabilities: HashMap<Capability, Proficiency>,
}

impl CapabilityProfile {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capability(mut self, capability: Capability, proficiency: Proficiency) -> Self {
        self.capabilities.insert(capability, proficiency);
        self
    }

    pub fn get(&self, capability: &Capability) -> Option<Proficiency> {
        self.capabilities.get(capability).copied()
    }

    pub fn set(&mut self, capability: Capability, proficiency: Proficiency) {
        self.capabilities.insert(capability, proficiency);
    }

    pub fn remove(&mut self, capability: &Capability) -> Option<Proficiency> {
        self.capabilities.remove(capability)
    }

    pub fn has(&self, capability: &Capability) -> bool {
        self.capabilities.contains_key(capability)
    }

    pub fn has_min(&self, capability: &Capability, min: Proficiency) -> bool {
        self.get(capability).map_or(false, |p| p >= min)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Capability, &Proficiency)> {
        self.capabilities.iter()
    }

    pub fn capabilities(&self) -> Vec<Capability> {
        self.capabilities.keys().cloned().collect()
    }

    pub fn merge(&mut self, other: &CapabilityProfile) {
        for (cap, prof) in &other.capabilities {
            self.capabilities
                .entry(cap.clone())
                .and_modify(|p| *p = (*p).max(*prof))
                .or_insert(*prof);
        }
    }

    pub fn category_proficiency(&self, category: CapabilityCategory) -> Proficiency {
        let profs: Vec<Proficiency> = self.capabilities
            .iter()
            .filter(|(c, _)| c.category() == category)
            .map(|(_, p)| *p)
            .collect();

        if profs.is_empty() {
            Proficiency::default()
        } else {
            Proficiency::new(
                (profs.iter().map(|p| p.value() as u32).sum::<u32>() / profs.len() as u32) as u8
            )
        }
    }
}

/// Capability requirements for a task.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CapabilityRequirements {
    required: Vec<(Capability, Proficiency)>,
    preferred: Vec<(Capability, Proficiency)>,
}

impl CapabilityRequirements {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn require(mut self, capability: Capability, min_proficiency: Proficiency) -> Self {
        self.required.push((capability, min_proficiency));
        self
    }

    pub fn prefer(mut self, capability: Capability, min_proficiency: Proficiency) -> Self {
        self.preferred.push((capability, min_proficiency));
        self
    }

    pub fn required(&self) -> &[(Capability, Proficiency)] {
        &self.required
    }

    pub fn preferred(&self) -> &[(Capability, Proficiency)] {
        &self.preferred
    }

    /// Check if a profile satisfies the required capabilities.
    pub fn satisfies(&self, profile: &CapabilityProfile) -> bool {
        self.required.iter().all(|(cap, min)| {
            profile.has_min(cap, *min)
        })
    }

    /// Calculate a match score (0.0 - 1.0) for a profile.
    pub fn score(&self, profile: &CapabilityProfile) -> f32 {
        if !self.satisfies(profile) {
            return 0.0;
        }

        let required_score: f32 = self.required.iter()
            .map(|(cap, min)| {
                profile.get(cap).map_or(0.0, |p| (p.value() as f32 / min.value().max(1) as f32).min(1.0))
            })
            .sum::<f32>() / self.required.len().max(1) as f32;

        let preferred_score: f32 = if self.preferred.is_empty() {
            1.0
        } else {
            self.preferred.iter()
                .map(|(cap, min)| {
                    profile.get(cap).map_or(0.0, |p| (p.value() as f32 / min.value().max(1) as f32).min(1.0))
                })
                .sum::<f32>() / self.preferred.len() as f32
        };

        (required_score * 0.7) + (preferred_score * 0.3)
    }
}