//! Core runtime interfaces and shared types for OpenFlash.
//!
//! This crate is the common foundation every other OpenFlash component
//! depends on. It currently contains error types and version information;
//! the full set of runtime interfaces will grow as the runtime is built.
//!
//! Nothing in this crate is feature-complete yet.

pub mod error;
pub mod status;
pub mod version;

pub use error::{Error, Result};
pub use status::ComponentStatus;
pub use version::{RUNTIME_NAME, VERSION};
