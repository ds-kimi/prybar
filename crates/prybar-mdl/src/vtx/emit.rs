use crate::{Error, Result};

/// VTX winds clockwise and SMD counter-clockwise, so each triangle is
/// emitted as (a, c, b).
pub fn emit(idx: &[u16], tristrip: bool, verts: &[u16], out: &mut Vec<[u16; 3]>) -> Result<()> {
    let id = |i: u16| {
        verts.get(usize::from(i)).copied().ok_or(Error::Invalid {
            what: "VTX vertex index",
            value: i.into(),
        })
    };
    let tris: Vec<[u16; 3]> = if tristrip {
        idx.windows(3)
            .enumerate()
            .map(|(n, w)| {
                if n % 2 == 0 {
                    [w[0], w[1], w[2]]
                } else {
                    [w[1], w[0], w[2]]
                }
            })
            .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
            .collect()
    } else {
        idx.as_chunks::<3>().0.to_vec()
    };
    for [a, b, c] in tris {
        out.push([id(a)?, id(c)?, id(b)?]);
    }
    Ok(())
}
