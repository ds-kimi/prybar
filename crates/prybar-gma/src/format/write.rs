use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use super::{Header, MAGIC};
use crate::{Error, Result};
use prybar_io::Writer;

const CHUNK: usize = 1 << 16;

/// `files` are (archive path, source file) in output order. Sizes and
/// CRCs come from a first read and the contents from a second, so a
/// multi-gigabyte addon never sits in memory; a file that changes in
/// between fails the pack instead of writing a table that lies. The
/// trailing CRC covers everything before it; gmod ignores it but it
/// helps detect truncated downloads. The GMA is written next to `out`
/// and renamed into place, so a failed pack leaves an older `out` intact.
pub(crate) fn write_to(h: &Header, files: &[(String, PathBuf)], out: &Path) -> Result<()> {
    let sums = files
        .iter()
        .map(|(_, path)| stream(path, &mut |_| Ok(())))
        .collect::<Result<Vec<_>>>()?;
    let head = head(h, files, &sums);
    let mut part = out.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let written = write_body(&head, files, &sums, &part);
    match written.and_then(|()| Ok(std::fs::rename(&part, out)?)) {
        Ok(()) => Ok(()),
        Err(e) => Err(e).inspect_err(|_| drop(std::fs::remove_file(&part))),
    }
}

fn write_body(
    head: &[u8],
    files: &[(String, PathBuf)],
    sums: &[(u64, u32)],
    part: &Path,
) -> Result<()> {
    let mut w = BufWriter::new(File::create(part)?);
    let mut crc = crc32fast::Hasher::new();
    crc.update(head);
    w.write_all(head)?;
    for ((rel, path), sum) in files.iter().zip(sums) {
        let copied = stream(path, &mut |chunk| {
            crc.update(chunk);
            w.write_all(chunk)
        })?;
        if copied != *sum {
            return Err(Error::Changed(rel.clone()));
        }
    }
    w.write_all(&crc.finalize().to_le_bytes())?;
    Ok(w.flush()?)
}

/// Feeds the file to `each` in chunks; returns its size and CRC.
fn stream(path: &Path, each: &mut dyn FnMut(&[u8]) -> std::io::Result<()>) -> Result<(u64, u32)> {
    let mut file = File::open(path)?;
    let (mut buf, mut size, mut crc) = (vec![0; CHUNK], 0u64, crc32fast::Hasher::new());
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok((size, crc.finalize()));
        }
        crc.update(&buf[..n]);
        each(&buf[..n])?;
        size += n as u64;
    }
}

fn head(h: &Header, files: &[(String, PathBuf)], sums: &[(u64, u32)]) -> Vec<u8> {
    let mut w = Writer::new();
    w.put_bytes(MAGIC)
        .put(h.version)
        .put(h.steam_id)
        .put(h.timestamp);
    for r in &h.required {
        w.put_cstr(r);
    }
    w.put(0u8);
    w.put_cstr(&h.name)
        .put_cstr(&h.description)
        .put_cstr(&h.author);
    w.put(h.addon_version);
    for (i, ((path, _), (size, crc))) in files.iter().zip(sums).enumerate() {
        let size = i64::try_from(*size).unwrap_or(i64::MAX);
        w.put(i as u32 + 1).put_cstr(path);
        w.put(size).put(*crc);
    }
    w.put(0u32);
    w.into_inner()
}
