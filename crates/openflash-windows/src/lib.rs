//! Windows compatibility layer for OpenFlash.
//!
//! Legacy Windows applications embedded the Adobe Flash Player ActiveX
//! control and communicated with it through COM. This crate isolates all of
//! that platform-specific integration so the rest of the runtime stays
//! portable.
//!
//! Nothing is implemented yet: no COM object is registered and no ActiveX
//! control exists. On non-Windows platforms this crate builds as a placeholder.

/// Current development status of this component.
pub const STATUS: openflash_core::ComponentStatus = openflash_core::ComponentStatus::Planned;

/// Whether the current build targets Windows.
pub const IS_WINDOWS: bool = cfg!(windows);

#[cfg(windows)]
pub mod activex;
