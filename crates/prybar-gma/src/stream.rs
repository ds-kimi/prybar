use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use crate::format::Entry;
use crate::index::index;
use crate::{Error, Result};
use prybar_io::safe_join;

/// [`crate::extract_all`] for a GMA on disk that is never loaded whole:
/// only the index is read into memory, each entry is copied in chunks
/// and checked against its CRC (0 means none, as in [`crate::Gma::read`]).
/// Every path is checked before anything
/// is written. Returns the entries.
pub fn extract_file(path: &Path, out: &Path) -> Result<Vec<Entry>> {
    let mut file = File::open(path)?;
    let (entries, start) = index(&mut file)?;
    for e in &entries {
        safe_join(out, &e.path).ok_or_else(|| Error::UnsafePath(e.path.clone()))?;
    }
    for e in &entries {
        copy_entry(&mut file, start, e, out)?;
    }
    Ok(entries)
}

/// A file that fails half way is removed: it holds wrong bytes under a
/// name the caller would trust. One that cannot be opened is not ours.
fn copy_entry(file: &mut File, start: u64, e: &Entry, out: &Path) -> Result<()> {
    let dest = safe_join(out, &e.path).ok_or_else(|| Error::UnsafePath(e.path.clone()))?;
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    file.seek(SeekFrom::Start(start + e.offset))?;
    let copied = copy_data(file, File::create(&dest)?, e);
    copied.inspect_err(|_| drop(std::fs::remove_file(&dest)))
}

fn copy_data(file: &mut File, mut dst: File, e: &Entry) -> Result<()> {
    let mut src = file.take(e.size);
    let (mut buf, mut crc, mut left) = (vec![0; 1 << 16], crc32fast::Hasher::new(), e.size);
    while left > 0 {
        let n = src.read(&mut buf)?;
        if n == 0 {
            return Err(Error::BadSize(e.path.clone()));
        }
        crc.update(&buf[..n]);
        dst.write_all(&buf[..n])?;
        left -= n as u64;
    }
    match e.crc == 0 || crc.finalize() == e.crc {
        true => Ok(()),
        false => Err(Error::Crc(e.path.clone())),
    }
}
