//! Sena Core — foundational types and interfaces.
//!
//! This crate has no Sena dependencies. It owns identity, capabilities,
//! shared state, action contracts, and the Minecraft client adapter boundary.

pub mod action;
pub mod capability;
pub mod client;
pub mod error;
pub mod event;
pub mod identity;
pub mod state;

pub use action::*;
pub use capability::*;
pub use client::*;
pub use error::*;
pub use event::*;
pub use identity::*;
pub use state::*;
