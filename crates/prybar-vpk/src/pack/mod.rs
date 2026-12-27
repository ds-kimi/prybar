mod collect;
mod place;
mod placer;
mod staged;

use crate::format::{archive_path, write_header, write_tree};
use crate::{Error, Result};
use collect::collect;
use place::place;
use prybar_io::Writer;
use staged::Staged;
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackOptions {
    /// 1 or 2.
    pub version: u32,
    /// `None` embeds all data in `out`; `Some(n)` splits it into
    /// `name_NNN.vpk` archives of about `n` bytes and needs `out` to end in `_dir.vpk`.
    pub chunk_size: Option<u64>,
}

/// Packs every file under `src`; returns the number of files. A pack that
/// fails leaves what was at `out` before, numbered archives included.
pub fn pack(src: &Path, out: &Path, opts: &PackOptions) -> Result<usize> {
    if !matches!(opts.version, 1 | 2) {
        return Err(Error::BadVersion(opts.version));
    }
    if opts.chunk_size.is_some() && archive_path(out, 0).is_none() {
        return Err(Error::BadOutputName);
    }
    let files = collect(src, out, opts.chunk_size.is_some())?;
    let mut staged = Staged::default();
    let (entries, embedded) = place(&files, out, opts.chunk_size, &mut staged)?;
    let tree = write_tree(&entries)?;
    let tree_size = u32::try_from(tree.len()).map_err(|_| Error::TooLarge)?;
    let data_size = u32::try_from(embedded.len()).map_err(|_| Error::TooLarge)?;
    let mut w = Writer::new();
    write_header(&mut w, opts.version, tree_size, data_size);
    // Three writes: joining them first would hold all the data twice.
    let mut file = staged.create(out)?;
    for part in [&w.into_inner(), &tree, &embedded] {
        file.write_all(part)?;
    }
    drop(file);
    staged.commit()?;
    Ok(entries.len())
}
