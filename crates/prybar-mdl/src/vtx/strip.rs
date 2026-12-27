use super::emit::emit;
use super::shape::{int, Shape};
use crate::read::{table, Source};
use crate::{Error, Result};

const STRIP_IS_TRISTRIP: u8 = 2;

/// `groups` is the mesh's `(strip group count, offset)` pair.
pub fn mesh_triangles(
    r: &Source,
    at: usize,
    groups: (i32, i32),
    sh: &Shape,
) -> Result<Vec<[u16; 3]>> {
    let mut out = Vec::new();
    for g in table(r, at, groups.0, groups.1, sh.group_stride)? {
        group(r, g, sh, &mut out)?;
    }
    Ok(out)
}

fn group(r: &Source, at: usize, sh: &Shape, out: &mut Vec<[u16; 3]>) -> Result<()> {
    let [vc, vo, ic, io, sc, so, _] = sh.group;
    let verts = verts(r, at, sh, (int(r, at + vc, sh.narrow)?, r.read(at + vo)?))?;
    let index_at = table(r, at, int(r, at + ic, sh.narrow)?, r.read(at + io)?, 2)?;
    let indices: Vec<u16> = index_at
        .iter()
        .map(|&i| r.read(i))
        .collect::<prybar_io::Result<_>>()?;
    let strips = (int(r, at + sc, sh.narrow)?, r.read(at + so)?);
    let mut left = indices.len();
    for s in table(r, at, strips.0, strips.1, sh.strip_stride)? {
        let (slice, tristrip) = strip(r, s, sh, &indices)?;
        left = left.wrapping_sub(slice.len());
        emit(slice, tristrip, &verts, out)?;
    }
    if sh.strict && left != 0 {
        return Err(Error::Invalid {
            what: "VTX strip group indices outside its strips",
            value: left as i64,
        });
    }
    Ok(())
}

/// The indices a strip covers, and whether they are a triangle strip.
fn strip<'i>(r: &Source, at: usize, sh: &Shape, indices: &'i [u16]) -> Result<(&'i [u16], bool)> {
    let [count_at, first_at, flags_at] = sh.strip;
    let first = usize::try_from(int(r, at + first_at, sh.narrow)?).unwrap_or(usize::MAX);
    let count = usize::try_from(int(r, at + count_at, sh.narrow)?).unwrap_or(usize::MAX);
    let slice = first
        .checked_add(count)
        .and_then(|end| indices.get(first..end))
        .ok_or(Error::Invalid {
            what: "VTX strip index range starting at",
            value: first as i64,
        })?;
    // Strips may share index ranges, so emitted triangles are charged too.
    r.charge(slice.len() * 6)?;
    Ok((slice, r.read::<u8>(at + flags_at)? & STRIP_IS_TRISTRIP != 0))
}

/// Mesh-relative vertex ids of a group; static-prop groups store them bare.
fn verts(r: &Source, at: usize, sh: &Shape, span: (i32, i32)) -> Result<Vec<u16>> {
    let flags: u8 = r.read(at + sh.group[6])?;
    let (stride, id) = if sh.static_flag != 0 && flags & sh.static_flag != 0 {
        (2, 0)
    } else {
        (sh.vert_stride, sh.vert_id)
    };
    Ok(table(r, at, span.0, span.1, stride)?
        .into_iter()
        .map(|v| r.read::<u16>(v + id))
        .collect::<prybar_io::Result<Vec<u16>>>()?)
}
