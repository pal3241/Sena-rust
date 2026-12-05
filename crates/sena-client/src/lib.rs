//! Sena Client — Azalea adapter behind the Sena client boundary.
//!
//! Only this crate is allowed to depend on Azalea. Everything above the
//! `MinecraftClientAdapter` boundary uses Sena types.

pub mod adapter;
pub mod connection;

pub use adapter::AzaleaClientAdapter;
pub use connection::ConnectionManager;
