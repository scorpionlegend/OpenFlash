//! The OpenFlash runtime: the crate that ties the components together.
//!
//! At this stage the runtime does not execute Flash content. Component
//! crates will be wired in here as they become functional.

use openflash_core::{Error, Result};

/// Current development status of this component.
pub const STATUS: openflash_core::ComponentStatus = openflash_core::ComponentStatus::Planned;

/// Run the OpenFlash runtime.
///
/// Not implemented yet: this always returns
/// [`Error::NotYetImplemented`](openflash_core::Error::NotYetImplemented).
pub fn run() -> Result<()> {
    Err(Error::NotYetImplemented("Flash runtime execution"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_reports_not_implemented() {
        assert!(matches!(run(), Err(Error::NotYetImplemented(_))));
    }
}
