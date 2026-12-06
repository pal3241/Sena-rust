//! Mapping from Sena's typed commands to Azalea client calls.

use azalea::core::entity_id::MinecraftEntityId;
use azalea::ecs::entity::Entity;
use azalea::entity::inventory::Inventory;
use azalea::pathfinder::goals::BlockPosGoal;
use azalea::pathfinder::PathfinderClientExt;
use azalea::world::WorldName;
use azalea::{BlockPos, Client};
use sena_core::{
    ClientCommand, ClientCommandResult, ClientError, Dimension, ItemIdentifier, WorldPosition,
};

pub(crate) fn execute_on_client(
    client: &Client,
    command: ClientCommand,
) -> Result<ClientCommandResult, ClientError> {
    match command {
        ClientCommand::Chat { message } => {
            if message.trim().is_empty() {
                return Ok(ClientCommandResult::failure(
                    "refusing to send an empty chat message",
                ));
            }
            client.chat(message);
            Ok(ClientCommandResult::success("chat message sent"))
        }
        ClientCommand::MoveTo { target } => {
            if let Some(dimension) = current_dimension(client) {
                if dimension != target.dimension {
                    return Ok(ClientCommandResult::failure(format!(
                        "target is in {:?} but the client is in {:?}",
                        target.dimension, dimension
                    )));
                }
            }
            client.start_goto(BlockPosGoal(block_pos(&target)));
            Ok(ClientCommandResult::success("pathfinding started"))
        }
        ClientCommand::MineBlock { position } => {
            client.start_mining(BlockPos::new(position.x, position.y, position.z));
            Ok(ClientCommandResult::success("mining started"))
        }
        ClientCommand::AttackEntity { entity_id } => match find_entity(client, entity_id) {
            Some(entity) => {
                client.attack(entity);
                Ok(ClientCommandResult::success(format!(
                    "attack sent for entity {entity_id}"
                )))
            }
            None => Ok(ClientCommandResult::failure(format!(
                "entity {entity_id} is not present"
            ))),
        },
        ClientCommand::InteractEntity { entity_id } => match find_entity(client, entity_id) {
            Some(entity) => {
                client.entity_interact(entity);
                Ok(ClientCommandResult::success(format!(
                    "interaction sent for entity {entity_id}"
                )))
            }
            None => Ok(ClientCommandResult::failure(format!(
                "entity {entity_id} is not present"
            ))),
        },
        ClientCommand::UseItem { item } => {
            let held = held_item(client);
            if held.as_ref() != Some(&item) {
                return Ok(ClientCommandResult::failure(format!(
                    "held item {} does not match the requested {item}",
                    held.map(|held| held.to_string())
                        .unwrap_or_else(|| "none".to_string())
                )));
            }
            client.start_use_item();
            Ok(ClientCommandResult::success("item use started"))
        }
        ClientCommand::DropItem { .. } => Err(ClientError::Unsupported(
            "dropping items is not wired in this build".to_string(),
        )),
        ClientCommand::Stop => {
            client.stop_pathfinding();
            Ok(ClientCommandResult::success("pathfinding stopped"))
        }
    }
}

fn block_pos(position: &WorldPosition) -> BlockPos {
    BlockPos::new(
        position.x.floor() as i32,
        position.y.floor() as i32,
        position.z.floor() as i32,
    )
}

fn current_dimension(client: &Client) -> Option<Dimension> {
    let world_name = client.get_component::<WorldName>()?;
    Some(match world_name.0.path() {
        "overworld" => Dimension::Overworld,
        "the_nether" => Dimension::Nether,
        "the_end" => Dimension::End,
        _ => Dimension::Custom(world_name.to_string()),
    })
}

fn find_entity(client: &Client, minecraft_id: u32) -> Option<Entity> {
    let mut ecs = client.ecs.write();
    let mut query = ecs.query::<(Entity, &MinecraftEntityId)>();
    query
        .iter(&ecs)
        .find(|(_, id)| id.0 == minecraft_id as i32)
        .map(|(entity, _)| entity)
}

fn held_item(client: &Client) -> Option<ItemIdentifier> {
    let inventory = client.get_component::<Inventory>()?;
    let player = inventory.inventory_menu.try_as_player()?;
    let index = 27 + inventory.selected_hotbar_slot as usize;
    let stack = player.inventory.get(index)?;
    if stack.count() <= 0 {
        return None;
    }
    Some(ItemIdentifier::new(format!(
        "minecraft:{}",
        stack.kind().to_str()
    )))
}
