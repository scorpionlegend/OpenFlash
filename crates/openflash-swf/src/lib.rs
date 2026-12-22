//! SWF parsing engine for OpenFlash.
//!
//! This crate is responsible for reading the SWF container format: the file
//! header, compressed and uncompressed bodies, the tag stream and embedded
//! assets. It is a work in progress and does not parse SWF files yet.

pub mod header;

/// Current development status of this component.
pub const STATUS: openflash_core::ComponentStatus = openflash_core::ComponentStatus::Planned;
