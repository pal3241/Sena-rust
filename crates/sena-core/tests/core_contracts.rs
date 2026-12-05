//! Contract tests for `sena-core` foundation types.
//!
//! These are written before the implementation. They must fail to compile
//! until the types and methods exist.

use sena_core::{
    AgentId, AgentState, BlockPosition, Capability, CapabilitySet, Dimension, InventorySlot,
    InventoryState, ItemIdentifier, ModuleId, WorldPosition,
};

#[test]
fn ids_are_unique_and_roundtrip_through_strings() {
    let first = AgentId::new();
    let second = AgentId::new();
    assert_ne!(first, second);

    let parsed: AgentId = first.to_string().parse().unwrap();
    assert_eq!(first, parsed);
}

#[test]
fn module_ids_are_namespaced_strings() {
    let module = ModuleId::from("survival");
    assert_eq!(module.as_str(), "survival");
    assert_eq!(module.to_string(), "survival");
}

#[test]
fn capability_sets_report_missing_requirements() {
    let mut set = CapabilitySet::new();
    set.insert(Capability::Mine);
    set.insert(Capability::Move);

    assert!(set.contains(&Capability::Mine));
    assert!(!set.contains(&Capability::Attack));
    assert_eq!(
        set.missing_all(&[Capability::Mine, Capability::Attack]),
        vec![Capability::Attack]
    );
}

#[test]
fn distance_is_euclidean_within_a_dimension() {
    let origin = WorldPosition::new(0.0, 0.0, 0.0);
    let target = WorldPosition::new(3.0, 4.0, 0.0);
    assert_eq!(origin.distance_to(&target), 5.0);
}

#[test]
fn distance_across_dimensions_is_infinite() {
    let overworld = WorldPosition::new(0.0, 0.0, 0.0);
    let nether = WorldPosition::new(0.0, 0.0, 0.0).in_dimension(Dimension::Nether);
    assert!(overworld.distance_to(&nether).is_infinite());
}

#[test]
fn block_positions_floor_world_coordinates() {
    let position = WorldPosition::new(1.9, -0.1, 2.0);
    assert_eq!(BlockPosition::from(&position), BlockPosition::new(1, -1, 2));
}

#[test]
fn inventory_counts_only_matching_items() {
    let item = ItemIdentifier::new("minecraft:oak_log");
    let inventory = InventoryState {
        slots: vec![
            InventorySlot {
                index: 0,
                item: Some(item.clone()),
                count: 3,
            },
            InventorySlot {
                index: 1,
                item: Some(ItemIdentifier::new("minecraft:dirt")),
                count: 10,
            },
            InventorySlot {
                index: 2,
                item: Some(item.clone()),
                count: 2,
            },
        ],
    };

    assert_eq!(inventory.total_count(&item), 5);
    assert_eq!(inventory.used_slots(), 3);
}

#[test]
fn default_agent_state_is_alive_and_empty() {
    let state = AgentState::new(AgentId::new());
    assert_eq!(state.health.current, 20.0);
    assert_eq!(state.hunger, 20.0);
    assert_eq!(state.inventory.used_slots(), 0);
    assert!(state.current_task.is_none());
}
