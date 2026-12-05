//! Sena Core — foundational types and interfaces.
//!
//! This crate has no Sena dependencies. It owns identity, capabilities,
//! shared state, action contracts, and the Minecraft client adapter boundary.

pub mod capability;
pub mod error;
pub mod event;
pub mod identity;
pub mod state;

pub use capability::*;
pub use error::*;
pub use event::*;
pub use identity::*;
pub use state::*;
