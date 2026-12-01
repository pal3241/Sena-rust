//! Event handlers for Minecraft client events.

use azalea::ecs::Event;
use sena_core::identity::*;
use sena_core::event::WorldPosition;
use sena_core::error::CoreError;

/// Event handler trait for processing Minecraft events.
pub trait EventHandler: Send + Sync {
    fn on_entity_spawned(&mut self, entity: Entity, entity_type: &str, position: WorldPosition) -> Result<(), CoreError>;
    fn on_entity_despawned(&mut self, entity: Entity) -> Result<(), CoreError>;
    fn on_entity_moved(&mut self, entity: Entity, new_position: WorldPosition) -> Result<(), CoreError>;
    fn on_block_changed(&mut self, position: WorldPosition, block_type: &str) -> Result<(), CoreError>;
    fn on_inventory_changed(&mut self, slot: u16, item: Option<ItemIdentifier>, count: u32) -> Result<(), CoreError>;
    fn on_health_changed(&mut self, health: f32, max_health: f32) -> Result<(), CoreError>;
    fn on_hunger_changed(&mut self, hunger: f32, max_hunger: f32) -> Result<(), CoreError>;
    fn on_chat_message(&mut self, sender: &str, message: &str) -> Result<(), CoreError>;
    fn on_disconnect(&mut self, reason: &str) -> Result<(), CoreError>;
}

/// Item identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemIdentifier {
    pub namespace: String,
    pub path: String,
    pub variant: Option<String>,
}

/// Default event handler that does nothing.
pub struct DefaultEventHandler;

impl EventHandler for DefaultEventHandler {
    fn on_entity_spawned(&mut self, _entity: Entity, _entity_type: &str, _position: WorldPosition) -> Result<(), CoreError> { Ok(()) }
    fn on_entity_despawned(&mut self, _entity: Entity) -> Result<(), CoreError> { Ok(()) }
    fn on_entity_moved(&mut self, _entity: Entity, _new_position: WorldPosition) -> Result<(), CoreError> { Ok(()) }
    fn on_block_changed(&mut self, _position: WorldPosition, _block_type: &str) -> Result<(), CoreError> { Ok(()) }
    fn on_inventory_changed(&mut self, _slot: u16, _item: Option<ItemIdentifier>, _count: u32) -> Result<(), CoreError> { Ok(()) }
    fn on_health_changed(&mut self, _health: f32, _max_health: f32) -> Result<(), CoreError> { Ok(()) }
    fn on_hunger_changed(&mut self, _hunger: f32, _max_hunger: f32) -> Result<(), CoreError> { Ok(()) }
    fn on_chat_message(&mut self, _sender: &str, _message: &str) -> Result<(), CoreError> { Ok(()) }
    fn on_disconnect(&mut self, _reason: &str) -> Result<(), CoreError> { Ok(()) }
}

/// Composite event handler that forwards to multiple handlers.
pub struct CompositeEventHandler {
    handlers: Vec<Box<dyn EventHandler>>,
}

impl CompositeEventHandler {
    pub fn new() -> Self {
        Self { handlers: Vec::new() }
    }

    pub fn add_handler(&mut self, handler: Box<dyn EventHandler>) {
        self.handlers.push(handler);
    }
}

impl EventHandler for CompositeEventHandler {
    fn on_entity_spawned(&mut self, entity: Entity, entity_type: &str, position: WorldPosition) -> Result<(), CoreError> {
        for handler in &mut self.handlers {
            handler.on_entity_spawned(entity, entity_type, position)?;
        }
        Ok(())
    }

    fn on_entity_despawned(&mut self, entity: Entity) -> Result<(), CoreError> {
        for handler in &mut self.handlers {
            handler.on_entity_despawned(entity)?;
        }
        Ok(())
    }

    fn on_entity_moved(&mut self, entity: Entity, new_position: WorldPosition) -> Result<(), CoreError> {
        for handler in &mut self.handlers {
            handler.on_entity_moved(entity, new_position)?;
        }
        Ok(())
    }

    fn on_block_changed(&mut self, position: WorldPosition, block_type: &str) -> Result<(), CoreError> {
        for handler in &mut self.handlers {
            handler.on_block_changed(position, block_type)?;
        }
        Ok(())
    }

    fn on_inventory_changed(&mut self, slot: u16, item: Option<ItemIdentifier>, count: u32) -> Result<(), CoreError> {
        for handler in &mut self.handlers {
            handler.on_inventory_changed(slot, item, count)?;
        }
        Ok(())
    }

    fn on_health_changed(&mut self, health: f32, max_health: f32) -> Result<(), CoreError> {
        for handler in &mut self.handlers {
            handler.on_health_changed(health, max_health)?;
        }
        Ok(())
    }

    fn on_hunger_changed(&mut self, hunger: f32, max_hunger: f32) -> Result<(), CoreError> {
        for handler in &mut self.handlers {
            handler.on_hunger_changed(hunger, max_hunger)?;
        }
        Ok(())
    }

    fn on_chat_message(&mut self, sender: &str, message: &str) -> Result<(), CoreError> {
        for handler in &mut self.handlers {
            handler.on_chat_message(sender, message)?;
        }
        Ok(())
    }

    fn on_disconnect(&mut self, reason: &str) -> Result<(), CoreError> {
        for handler in &mut self.handlers {
            handler.on_disconnect(reason)?;
        }
        Ok(())
    }
}

impl Default for CompositeEventHandler {
    fn default() -> Self {
        Self::new()
    }
}