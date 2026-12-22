//! Core runtime interfaces and shared types for OpenFlash.
//!
//! This crate is the common foundation every other OpenFlash component
//! depends on. It defines the error model, component status reporting, and
//! the platform-independent interfaces between the runtime and its
//! environments: the host application, the presentation backend, audio
//! output, the clock and persistent storage.
//!
//! The interfaces are intentionally small and may evolve as the runtime is
//! built; nothing here is feature-complete yet.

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
