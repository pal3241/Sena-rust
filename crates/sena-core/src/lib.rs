//! Sena Core - Foundational types and interfaces for the Sena multi-agent system.
//!
//! This crate provides the core identity types, capability definitions, event/command
//! structures, and shared state contracts used across all Sena subsystems.

pub mod identity;
pub mod capability;
pub mod event;
pub mod command;
pub mod state;
pub mod error;

pub use identity::*;
pub use capability::*;
pub use event::*;
pub use command::*;
pub use state::*;
pub use error::*;