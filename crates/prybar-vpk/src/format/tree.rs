use crate::entry::join_path;
use crate::{Entry, Error, Result};
use prybar_io::{Cursor, Reader};

/// Generous cap for one tree string; real names are far shorter.
const MAX_STR: usize = 4096;
const TERMINATOR: u16 = 0xffff;
/// Every file repeats its folder's name in `Entry::path`, so a long name
/// on 20-byte records could grow a small file two hundredfold in memory.
/// Real paths take a few times their share of the tree at most.
const PATHS_BASE: usize = 64 << 20;
const PATHS_PER_BYTE: usize = 8;

/// `tree` must be sliced to the header + tree region so a forged tree
/// cannot read into file data.
pub(crate) fn parse_tree(tree: Reader, start: usize) -> Result<Vec<Entry>> {
    let mut c = Cursor::new(tree, start);
    let mut out = Vec::new();
    let cap = PATHS_BASE + tree.len().saturating_mul(PATHS_PER_BYTE);
    let mut count = 0;
    loop {
        let ext = c.text(MAX_STR)?;
        if ext.is_empty() {
            return Ok(out);
        }
        loop {
            let dir = c.text(MAX_STR)?;
            if dir.is_empty() {
                break;
            }
            loop {
                let name = c.text(MAX_STR)?;
                if name.is_empty() {
                    break;
                }
                let path = join_path(&ext, &dir, &name);
                count += path.len();
                if count > cap {
                    return Err(prybar_io::Error::CountTooLarge { count, cap }.into());
                }
                out.push(parse_entry(&mut c, path)?);
            }
        }
    }
}

fn parse_entry(c: &mut Cursor, path: String) -> Result<Entry> {
    let crc = c.read::<u32>()?;
    let preload_len = c.read::<u16>()?;
    let archive_index = c.read::<u16>()?;
    let offset = c.read::<u32>()?;
    let length = c.read::<u32>()?;
    if c.read::<u16>()? != TERMINATOR {
        return Err(Error::BadTerminator(c.pos - 2));
    }
    let preload = c.bytes(usize::from(preload_len))?.to_vec();
    Ok(Entry {
        path,
        crc,
        preload,
        archive_index,
        offset,
        length,
    })
}
