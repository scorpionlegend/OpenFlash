//! Development status reporting for runtime components.

/// Development status of a runtime component.
///
/// Each component crate exports a `STATUS` constant so tooling and the
/// runtime can report what is actually implemented, instead of relying on
/// optimistic documentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ComponentStatus {
    /// Designed, but no implementation yet.
    Planned,
    /// Actively being implemented.
    InProgress,
    /// Implemented, but compatibility has not been validated.
    Experimental,
    /// Implemented and covered by compatibility tests.
    Complete,
}

impl ComponentStatus {
    /// A short human-readable label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::InProgress => "in progress",
            Self::Experimental => "experimental",
            Self::Complete => "complete",
        }
    }
}
