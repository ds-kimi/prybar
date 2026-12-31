use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::format::{parse_header, parse_table, Entry};
use crate::{Error, Result};
use prybar_io::{Cursor, Reader};

/// The header and table sit at the front; a table larger than this is
/// not an addon anyone made.
const MAX_INDEX: u64 = 64 << 20;

/// The entries of a GMA on disk without reading their data, for a search
/// over gigabytes of addons.
pub fn read_entries(path: &Path) -> Result<Vec<Entry>> {
    let (entries, _) = index(&mut File::open(path)?)?;
    Ok(entries)
}

/// Reads a growing prefix until header and table parse, so a small addon
/// costs one small read; returns the entries and where their data starts.
pub(crate) fn index(file: &mut File) -> Result<(Vec<Entry>, u64)> {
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
            // More bytes cannot turn another kind of file into an addon.
            Err(e @ (Error::BadMagic | Error::BadVersion(_))) => return Err(e),
            Err(e) if want >= len || want >= MAX_INDEX => return Err(e),
            Err(_) => want = (want * 4).min(len).min(MAX_INDEX),
        }
    }
}
