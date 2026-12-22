//! Graphics engine for OpenFlash.
//!
//! This crate will implement vector shapes, bitmaps, text, gradients,
//! transformations, clipping and masks. Rendering is not implemented yet;
//! only foundational geometry types exist.

pub mod geom;

/// Current development status of this component.
pub const STATUS: openflash_core::ComponentStatus = openflash_core::ComponentStatus::Planned;
