//! Flag edits that keep every payload byte, for files the writer cannot
//! re-encode (animated, cubemap, volume) or that only need new flags.

use super::format::ENVMAP;
use crate::error::{Error, Result};
use crate::header::Header;

/// Returns `bytes` with the header flags replaced by `flags`.
pub fn set_flags(bytes: &[u8], flags: u32) -> Result<Vec<u8>> {
    let h = Header::parse(bytes)?;
    if (h.flags ^ flags) & ENVMAP != 0 {
        return Err(Error::EnvmapFlag);
    }
    let mut out = bytes.to_vec();
    // Header::parse read offsets past 20..24, so the range exists.
    out[20..24].copy_from_slice(&flags.to_le_bytes());
    Ok(out)
}
