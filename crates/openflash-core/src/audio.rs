//! Audio output abstraction.

use std::time::Duration;

use crate::Result;

/// Format of an audio output stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    /// Samples per second per channel.
    pub sample_rate: u32,
    /// Number of interleaved channels (1 = mono, 2 = stereo).
    pub channels: u16,
}

/// A sink for mixed audio samples.
///
/// Samples are interleaved `f32` in `[-1.0, 1.0]`, frame-major (for stereo:
/// left, right, left, right, ...).
pub trait AudioOutput {
    /// The stream format this output accepts.
    fn format(&self) -> AudioFormat;

    /// Queue interleaved samples for playback.
    ///
    /// Returns the number of samples accepted, which may be less than
    /// `samples.len()` when the backend buffer is full. `0` means the caller
    /// should retry later.
    fn write(&mut self, samples: &[f32]) -> Result<usize>;

    /// Pause playback, keeping queued samples.
    fn pause(&mut self) -> Result<()>;

    /// Resume playback after [`AudioOutput::pause`].
    fn resume(&mut self) -> Result<()>;

    /// Discard queued samples.
    fn flush(&mut self) -> Result<()>;

    /// Estimated playback latency of queued samples.
    fn latency(&self) -> Duration {
        Duration::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::{AudioFormat, AudioOutput};
    use crate::Result;
    use std::time::Duration;

    struct NullAudio;

    impl AudioOutput for NullAudio {
        fn format(&self) -> AudioFormat {
            AudioFormat {
                sample_rate: 44_100,
                channels: 2,
            }
        }

        fn write(&mut self, samples: &[f32]) -> Result<usize> {
            Ok(samples.len())
        }

        fn pause(&mut self) -> Result<()> {
            Ok(())
        }

        fn resume(&mut self) -> Result<()> {
            Ok(())
        }

        fn flush(&mut self) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn audio_output_is_object_safe() {
        let mut output = NullAudio;
        let dynamic: &mut dyn AudioOutput = &mut output;
        assert_eq!(dynamic.format().channels, 2);
        assert_eq!(dynamic.write(&[0.0, 1.0]).unwrap(), 2);
        assert_eq!(dynamic.latency(), Duration::ZERO);
    }
}
