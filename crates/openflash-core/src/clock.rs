//! Time source abstraction.
//!
//! The runtime never reads the wall clock directly. Every component that
//! needs time takes a [`Clock`], so tests can drive time deterministically
//! with a [`ManualClock`].

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// A monotonic time source measured from the clock's origin.
///
/// # Contract
///
/// - Successive readings never decrease: a later call returns a [`Duration`]
///   greater than or equal to an earlier one. The origin is arbitrary; only
///   differences between readings are meaningful.
/// - Implementations should be cheap and non-blocking, because the playback
///   loop may read the clock every frame.
/// - Precision is whatever the underlying source provides; no rounding is
///   guaranteed.
/// - The trait requires neither [`Send`] nor [`Sync`]. An implementation
///   shared across threads must provide those guarantees itself.
///
/// # Examples
///
/// ```
/// use openflash_core::{Clock, ManualClock};
/// use std::time::Duration;
///
/// let clock = ManualClock::new();
/// clock.advance(Duration::from_millis(16));
/// assert_eq!(clock.elapsed(), Duration::from_millis(16));
/// ```
pub trait Clock {
    /// Time elapsed since the clock's origin.
    fn elapsed(&self) -> Duration;
}

/// A [`Clock`] backed by the operating system's monotonic timer.
///
/// The origin is the moment the clock is created. The underlying timer is
/// monotonic and unaffected by wall-clock adjustments, so readings are safe
/// to use for playback intervals.
#[derive(Debug)]
pub struct SystemClock {
    start: Instant,
}

impl SystemClock {
    /// Create a clock whose origin is now.
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }
}

/// A [`Clock`] advanced explicitly by the caller, for tests.
///
/// Elapsed time is stored in an atomic nanosecond counter, so the clock is
/// [`Sync`] and can be shared with the code under test.
/// [`ManualClock::advance`] and [`ManualClock::set`] saturate instead of
/// wrapping on overflow.
#[derive(Debug, Default)]
pub struct ManualClock {
    elapsed_nanos: AtomicU64,
}

impl ManualClock {
    /// Create a clock at time zero.
    pub const fn new() -> Self {
        Self {
            elapsed_nanos: AtomicU64::new(0),
        }
    }

    /// Advance the clock by `delta`, saturating at the maximum
    /// representable time.
    ///
    /// Safe to call concurrently: updates are atomic.
    pub fn advance(&self, delta: Duration) {
        let delta = nanos(delta);
        let mut current = self.elapsed_nanos.load(Ordering::Relaxed);
        loop {
            let next = current.saturating_add(delta);
            match self.elapsed_nanos.compare_exchange_weak(
                current,
                next,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(observed) => current = observed,
            }
        }
    }

    /// Set the elapsed time, saturating at the maximum representable time.
    pub fn set(&self, elapsed: Duration) {
        self.elapsed_nanos.store(nanos(elapsed), Ordering::Relaxed);
    }
}

impl Clock for ManualClock {
    fn elapsed(&self) -> Duration {
        Duration::from_nanos(self.elapsed_nanos.load(Ordering::Relaxed))
    }
}

fn nanos(duration: Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::{Clock, ManualClock, SystemClock};
    use std::time::Duration;

    #[test]
    fn manual_clock_starts_at_zero() {
        assert_eq!(ManualClock::new().elapsed(), Duration::ZERO);
    }

    #[test]
    fn manual_clock_advances() {
        let clock = ManualClock::new();
        clock.advance(Duration::from_millis(250));
        clock.advance(Duration::from_millis(250));
        assert_eq!(clock.elapsed(), Duration::from_millis(500));
    }

    #[test]
    fn manual_clock_can_be_set() {
        let clock = ManualClock::new();
        clock.set(Duration::from_secs(3));
        assert_eq!(clock.elapsed(), Duration::from_secs(3));
    }

    #[test]
    fn manual_clock_saturates() {
        let clock = ManualClock::new();
        clock.set(Duration::from_nanos(u64::MAX));
        clock.advance(Duration::from_secs(1));
        assert_eq!(clock.elapsed(), Duration::from_nanos(u64::MAX));
    }

    #[test]
    fn system_clock_is_monotonic() {
        let clock = SystemClock::new();
        let first = clock.elapsed();
        let second = clock.elapsed();
        assert!(second >= first);
    }
}
