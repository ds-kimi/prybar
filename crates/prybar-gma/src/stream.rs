use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use crate::format::{parse_header, parse_table, Entry};
use crate::{Error, Result};
use prybar_io::{safe_join, Cursor, Reader};

/// The header and table sit at the front; a table larger than this is
/// not an addon anyone made.
const MAX_INDEX: u64 = 64 << 20;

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

/// Reads a growing prefix until header and table parse, so a small addon
/// costs one small read; returns the entries and where their data starts.
fn index(file: &mut File) -> Result<(Vec<Entry>, u64)> {
    let len = file.metadata()?.len();
    let mut want = len.min(1 << 16);
    loop {
        let mut head = Vec::new();
        file.seek(SeekFrom::Start(0))?;
        Read::by_ref(file).take(want).read_to_end(&mut head)?;
        let mut c = Cursor::new(Reader::new(&head), 0);
        let parsed = parse_header(&mut c).and_then(|_| parse_table(&mut c));
        match parsed {
            Ok(entries) => {
                let start = c.pos as u64;
                let total = entries.last().map_or(0, |e| e.offset + e.size);
                let fits = start.checked_add(total).is_some_and(|end| end <= len);
                return fits
                    .then_some((entries, start))
                    .ok_or_else(|| Error::BadSize("data block".into()));
            }
            Err(e) if want >= len || want >= MAX_INDEX => return Err(e),
            Err(_) => want = (want * 4).min(len).min(MAX_INDEX),
        }
    }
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
