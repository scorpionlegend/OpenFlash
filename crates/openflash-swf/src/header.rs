//! SWF file header types.
//!
//! Header parsing is not implemented yet.

use openflash_core::{Error, Result};

/// Compression signature of an SWF file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwfSignature {
    /// Uncompressed body (`FWS`).
    Uncompressed,
    /// zlib-compressed body (`CWS`).
    Zlib,
    /// LZMA-compressed body (`ZWS`).
    Lzma,
}

/// The fixed header at the start of every SWF file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwfHeader {
    /// Compression signature.
    pub signature: SwfSignature,
    /// SWF format version.
    pub version: u8,
    /// Total uncompressed file length, as declared in the header.
    pub file_length: u32,
}

/// Parse an SWF header from raw bytes.
///
/// Not implemented yet: this always returns
/// [`Error::NotYetImplemented`](openflash_core::Error::NotYetImplemented).
pub fn parse_header(_bytes: &[u8]) -> Result<SwfHeader> {
    Err(Error::NotYetImplemented("SWF header parsing"))
}
