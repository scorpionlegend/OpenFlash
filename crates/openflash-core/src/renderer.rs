//! Presentation backend abstraction.
//!
//! The graphics engine renders into a [`FrameBuffer`] and hands it to a
//! [`Renderer`], which displays it in a window, an offscreen test buffer or a
//! GPU surface.

use crate::{Error, Result};

/// A finished frame of 8-bit RGBA pixels, ready to present.
///
/// Rows are stored top-left origin in row-major order, with `stride` bytes
/// between the start of consecutive rows. Alpha is straight (not
/// premultiplied). A frame is a borrowed view: it never outlives the pixel
/// buffer it was created from.
///
/// Fields are private and construction goes through [`FrameBuffer::new`], so
/// an invalid layout cannot be represented.
///
/// # Layout
///
/// Pixel `(x, y)` starts at byte `y * stride + x * 4` and stores `R`, `G`,
/// `B`, `A` in that order. `stride` may exceed `width * 4` to allow row
/// padding.
///
/// # Examples
///
/// ```
/// use openflash_core::FrameBuffer;
///
/// // A 2x2 RGBA image with no row padding.
/// let pixels = [0u8; 2 * 2 * 4];
/// let frame = FrameBuffer::new(2, 2, 8, &pixels).unwrap();
/// assert_eq!(frame.width(), 2);
/// assert_eq!(frame.stride(), 8);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameBuffer<'a> {
    width: u32,
    height: u32,
    stride: usize,
    pixels: &'a [u8],
}

impl<'a> FrameBuffer<'a> {
    /// Validate and construct a frame buffer.
    ///
    /// `stride` must be at least `width * 4` bytes and `pixels` must hold at
    /// least `stride * height` bytes. Zero-sized frames are allowed.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidData`] when the stride is too small, the
    /// buffer is too short, or the dimensions overflow the address space.
    pub fn new(width: u32, height: u32, stride: usize, pixels: &'a [u8]) -> Result<Self> {
        let min_stride = (width as usize).checked_mul(4).ok_or_else(|| {
            Error::InvalidData(format!("frame width {width} overflows the address space"))
        })?;
        if stride < min_stride {
            return Err(Error::InvalidData(format!(
                "frame stride {stride} is smaller than width {width} * 4 bytes"
            )));
        }
        let required = stride.checked_mul(height as usize).ok_or_else(|| {
            Error::InvalidData("frame dimensions overflow the address space".to_string())
        })?;
        if pixels.len() < required {
            return Err(Error::InvalidData(format!(
                "frame buffer has {} bytes but {required} are required",
                pixels.len()
            )));
        }
        Ok(Self {
            width,
            height,
            stride,
            pixels,
        })
    }

    /// Width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Bytes between the start of consecutive rows.
    pub fn stride(&self) -> usize {
        self.stride
    }

    /// RGBA pixel data.
    ///
    /// This is the full buffer passed to [`FrameBuffer::new`]; it may be
    /// longer than `stride * height`.
    pub fn pixels(&self) -> &'a [u8] {
        self.pixels
    }
}

/// A target that displays finished frames.
///
/// Implementations include on-screen windows, offscreen buffers used by
/// tests, and GPU-backed surfaces later. The trait deliberately carries no
/// drawing commands yet: the graphics engine renders into a pixel buffer and
/// hands the result to the backend. Richer draw interfaces may be added as
/// the engine grows.
///
/// # Contract
///
/// - [`Renderer::present`] receives a borrowed frame valid only for the call;
///   the implementation must copy or display it before returning.
/// - Callers present frames matching the current [`Renderer::size`].
///   Implementations may reject mismatched frames with
///   [`Error::InvalidData`], or scale them, but must not panic.
/// - [`Renderer::resize`] may discard pending content. Zero dimensions are
///   allowed, for example for a minimized window.
/// - Implementations report failures as [`Error`] values and must leave the
///   renderer in a consistent state afterwards; they must never panic.
/// - The trait requires neither [`Send`] nor [`Sync`].
pub trait Renderer {
    /// Size of the render target in pixels.
    fn size(&self) -> (u32, u32);

    /// Resize the render target.
    fn resize(&mut self, width: u32, height: u32) -> Result<()>;

    /// Present a finished frame.
    fn present(&mut self, frame: FrameBuffer<'_>) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::{FrameBuffer, Renderer};
    use crate::Result;

    struct NullRenderer;

    impl Renderer for NullRenderer {
        fn size(&self) -> (u32, u32) {
            (0, 0)
        }

        fn resize(&mut self, _width: u32, _height: u32) -> Result<()> {
            Ok(())
        }

        fn present(&mut self, _frame: FrameBuffer<'_>) -> Result<()> {
            Ok(())
        }
    }

    #[test]
    fn frame_buffer_accepts_padded_rows() {
        let pixels = [0u8; 20];
        let frame = FrameBuffer::new(2, 2, 10, &pixels).unwrap();
        assert_eq!(frame.width(), 2);
        assert_eq!(frame.height(), 2);
        assert_eq!(frame.stride(), 10);
        assert_eq!(frame.pixels().len(), 20);
    }

    #[test]
    fn frame_buffer_rejects_short_stride() {
        let pixels = [0u8; 16];
        assert!(FrameBuffer::new(2, 2, 7, &pixels).is_err());
    }

    #[test]
    fn frame_buffer_rejects_short_buffer() {
        let pixels = [0u8; 15];
        assert!(FrameBuffer::new(2, 2, 8, &pixels).is_err());
    }

    #[test]
    fn frame_buffer_allows_empty_frames() {
        assert!(FrameBuffer::new(0, 0, 0, &[]).is_ok());
    }

    #[test]
    fn renderer_is_object_safe() {
        let mut renderer = NullRenderer;
        let dynamic: &mut dyn Renderer = &mut renderer;
        assert_eq!(dynamic.size(), (0, 0));
        assert!(dynamic.resize(16, 16).is_ok());
    }
}
