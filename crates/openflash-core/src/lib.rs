//! Core runtime interfaces and shared types for OpenFlash.
//!
//! This crate is the common foundation every other OpenFlash component
//! depends on. It defines the error model, component status reporting, and
//! the platform-independent interfaces between the runtime and its
//! environments: the host application, the presentation backend, audio
//! output, the clock and persistent storage.
//!
//! # Interface contracts
//!
//! The interfaces in this crate follow a few shared conventions:
//!
//! - **Object safety.** Every interface trait is usable as a `dyn` trait
//!   object, so backends can be selected at runtime.
//! - **Threading.** No trait requires [`Send`] or [`Sync`]; each
//!   implementation decides its threading guarantees and documents them.
//! - **Errors, not panics.** Fallible operations return [`Result`]. Invalid
//!   input from the runtime or from content produces an [`Error`], never a
//!   panic. [`Error::Unsupported`] reports a capability the backend does not
//!   provide.
//! - **Determinism.** Time and other ambient inputs are injected through
//!   interfaces such as [`Clock`], so engines can run deterministically in
//!   tests.
//! - **Untrusted input.** Frames, names, URLs, samples and host values may
//!   come from content or the operating system; implementations validate
//!   them instead of trusting them.
//!
//! The interfaces are intentionally small and may evolve as the runtime is
//! built; nothing here is feature-complete yet.

#![warn(missing_docs)]

pub mod audio;
pub mod clock;
pub mod error;
pub mod host;
pub mod renderer;
pub mod status;
pub mod storage;
pub mod version;

pub use audio::{AudioFormat, AudioOutput};
pub use clock::{Clock, ManualClock, SystemClock};
pub use error::{Error, Result};
pub use host::{ExternalValue, HostApplication};
pub use renderer::{FrameBuffer, Renderer};
pub use status::ComponentStatus;
pub use storage::Storage;
pub use version::{RUNTIME_NAME, VERSION};
