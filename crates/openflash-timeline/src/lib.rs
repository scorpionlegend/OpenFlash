//! Timeline engine for OpenFlash.
//!
//! This crate will manage frames, movie clips, sprites, playback and timeline
//! events. No playback logic exists yet.

/// Current development status of this component.
pub const STATUS: openflash_core::ComponentStatus = openflash_core::ComponentStatus::Planned;

/// A frame rate in frames per second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameRate(f32);

impl FrameRate {
    /// The conventional SWF default of 24 frames per second.
    pub const DEFAULT: Self = Self(24.0);

    /// Create a frame rate, returning `None` for non-positive values.
    pub fn new(fps: f32) -> Option<Self> {
        (fps.is_finite() && fps > 0.0).then_some(Self(fps))
    }

    /// The rate in frames per second.
    pub fn fps(self) -> f32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::FrameRate;

    #[test]
    fn rejects_invalid_rates() {
        assert!(FrameRate::new(0.0).is_none());
        assert!(FrameRate::new(-1.0).is_none());
        assert!(FrameRate::new(f32::NAN).is_none());
    }

    #[test]
    fn accepts_positive_rates() {
        assert_eq!(FrameRate::new(30.0).map(FrameRate::fps), Some(30.0));
    }
}
