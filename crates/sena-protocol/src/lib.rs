//! Sena Protocol - Communication protocol for internal and external messaging.
//!
//! Provides message envelopes, schema versioning, serialization, and validation
//! for all Sena inter-component communication.

pub mod envelope;
pub mod serialization;
pub mod validation;
pub mod schema;

pub use envelope::*;
pub use serialization::*;
pub use validation::*;
pub use schema::*;