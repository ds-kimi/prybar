use crate::{Error, Result};
use std::io::Write;

/// Every GMA starts with this; anything else from the Workshop is the
/// pre-2013 format, an LZMA-alone stream holding the GMA.
const MAGIC: &[u8] = b"GMAD";

/// Turns a Workshop download into GMA bytes: plain GMAs pass through,
/// legacy `.bin` items are decompressed. `cap` bounds the output so a
/// forged size header cannot fill memory.
pub fn workshop_bytes(data: Vec<u8>, cap: usize) -> Result<Vec<u8>> {
    if data.starts_with(MAGIC) {
        return Ok(data);
    }
    let mut out = Capped {
        buf: Vec::new(),
        cap,
    };
    // A dictionary over 256 MiB is not something GMod ever wrote.
    let options = lzma_rs::decompress::Options {
        memlimit: Some(256 << 20),
        ..Default::default()
    };
    lzma_rs::lzma_decompress_with_options(&mut data.as_slice(), &mut out, &options)
        .map_err(|e| Error::Legacy(e.to_string()))?;
    if !out.buf.starts_with(MAGIC) {
        return Err(Error::BadMagic);
    }
    Ok(out.buf)
}

struct Capped {
    buf: Vec<u8>,
    cap: usize,
}

impl Write for Capped {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.buf.len().saturating_add(bytes.len()) > self.cap {
            return Err(std::io::Error::other("decompressed addon is too large"));
        }
        self.buf.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
