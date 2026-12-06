//! Observation cache and mapping from Azalea's ECS to Sena types.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;

use azalea::core::entity_id::MinecraftEntityId;
use azalea::ecs::entity::Entity;
use azalea::entity::inventory::Inventory;
use azalea::entity::metadata::{AbstractMonster, Health, Player};
use azalea::entity::{EntityKindComponent, LookDirection, Position};
use azalea::local_player::Hunger;
use azalea::world::WorldName;
use azalea::Client;
use chrono::Utc;
use sena_core::{
    ClientError, Dimension, EntityObservation, InventorySlot, InventoryState, ItemIdentifier,
    WorldObservation, WorldPosition,
};

/// Thread-safe snapshot of the last world observation.
#[derive(Debug, Default)]
pub struct ObservationCache {
    observation: RwLock<WorldObservation>,
    sequence: AtomicU64,
}

impl ObservationCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Store a fresh observation, stamping it with a new sequence number.
    pub fn store(&self, mut observation: WorldObservation) -> u64 {
        let sequence = self.sequence.fetch_add(1, Ordering::SeqCst) + 1;
        observation.sequence = sequence;
        observation.observed_at = Some(Utc::now());
        observation.stale = false;

        let mut current = self
            .observation
            .write()
            .unwrap_or_else(|error| error.into_inner());
        *current = observation;
        sequence
    }

    pub fn snapshot(&self) -> WorldObservation {
        self.observation
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub fn mark_stale(&self) {
        self.observation
            .write()
            .unwrap_or_else(|error| error.into_inner())
            .stale = true;
    }

    pub fn sequence(&self) -> u64 {
        self.sequence.load(Ordering::SeqCst)
    }
}

/// Read one observation from a live Azalea client.
pub(crate) fn observe_client(client: &Client) -> Result<WorldObservation, ClientError> {
    let world_name = client.get_component::<WorldName>().map(|name| name.clone());
    let dimension = world_name.as_ref().map(dimension_from).unwrap_or_default();

    let position = client
        .get_component::<Position>()
        .map(|position| *position)
        .ok_or_else(|| ClientError::Internal("client has no position yet".to_string()))?;
    let position =
        WorldPosition::new(position.x, position.y, position.z).in_dimension(dimension.clone());

    let health = client
        .get_component::<Health>()
        .map(|health| health.0)
        .ok_or_else(|| ClientError::Internal("client has no health component".to_string()))?;
    let hunger = client
        .get_component::<Hunger>()
        .map(|hunger| hunger.food as f32)
        .unwrap_or(20.0);
    let rotation = client
        .get_component::<LookDirection>()
        .map(|look| (look.y_rot(), look.x_rot()))
        .unwrap_or((0.0, 0.0));
    let inventory = client
        .get_component::<Inventory>()
        .map(|inventory| inventory_state(&inventory))
        .unwrap_or_default();
    let entities = world_name
        .as_ref()
        .map(|world_name| nearby_entities(client, &position, world_name))
        .unwrap_or_default();

    Ok(WorldObservation {
        sequence: 0,
        observed_at: None,
        stale: false,
        position,
        rotation,
        health,
        max_health: 20.0,
        hunger,
        inventory,
        entities,
        blocks: Vec::new(),
    })
}

fn dimension_from(world_name: &WorldName) -> Dimension {
    match world_name.0.path() {
        "overworld" => Dimension::Overworld,
        "the_nether" => Dimension::Nether,
        "the_end" => Dimension::End,
        _ => Dimension::Custom(world_name.to_string()),
    }
}

fn inventory_state(inventory: &Inventory) -> InventoryState {
    let Some(player) = inventory.inventory_menu.try_as_player() else {
        return InventoryState::default();
    };

    let slots = player
        .inventory
        .iter()
        .enumerate()
        .map(|(index, stack)| {
            let count = stack.count().max(0) as u32;
            if count == 0 {
                InventorySlot::empty(index as u16)
            } else {
                InventorySlot {
                    index: index as u16,
                    item: Some(ItemIdentifier::new(format!(
                        "minecraft:{}",
                        stack.kind().to_str()
                    ))),
                    count,
                }
            }
        })
        .collect();

    InventoryState { slots }
}

fn nearby_entities(
    client: &Client,
    origin: &WorldPosition,
    world_name: &WorldName,
) -> Vec<EntityObservation> {
    let mut ecs = client.ecs.write();
    let mut query = ecs.query::<(
        Entity,
        &MinecraftEntityId,
        &Position,
        &WorldName,
        &EntityKindComponent,
        Option<&Health>,
        Option<&AbstractMonster>,
        Option<&Player>,
    )>();

    let mut entities = Vec::new();
    for (_, id, position, world, kind, health, monster, player) in query.iter(&ecs) {
        if world != world_name {
            continue;
        }

        let position = WorldPosition::new(position.x, position.y, position.z)
            .in_dimension(origin.dimension.clone());
        let distance = origin.distance_to(&position);
        if distance > 64.0 {
            continue;
        }

        entities.push(EntityObservation {
            entity_id: id.0.max(0) as u32,
            kind: format!("minecraft:{}", kind.0.to_str()),
            position,
            health: health.map(|health| health.0),
            hostile: monster.is_some(),
            player: player.is_some(),
            distance,
        });
    }

    entities.sort_by(|left, right| {
        left.distance
            .partial_cmp(&right.distance)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    entities
}
