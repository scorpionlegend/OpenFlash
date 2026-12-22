//! Version information for the OpenFlash runtime.

/// Human-readable project name.
pub const RUNTIME_NAME: &str = "OpenFlash";

/// The current OpenFlash runtime version, taken from the workspace manifest.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
