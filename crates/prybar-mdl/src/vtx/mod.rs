//! VTX (optimized model, version 7, and 107 for MDL 2531): per-LOD
//! triangle lists that index into the vertices of each mesh.

mod emit;
mod shape;
mod strip;
mod tree;

use crate::read::{table, Source};
use crate::Result;
use prybar_io::Reader;
use shape::Shape;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VtxLod {
    pub switch_point: f32,
    /// One list per MDL mesh; indices are mesh-relative VVD vertex ids.
    pub meshes: Vec<Vec<[u16; 3]>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Vtx {
    pub checksum: i32,
    /// `[body part][model][lod]`, mirroring the MDL body part tree.
    pub body_parts: Vec<Vec<Vec<VtxLod>>>,
}

pub fn parse_vtx(data: &[u8]) -> Result<Vtx> {
    // 107 is the only other version known; anything else reads as 7, as before.
    if Reader::new(data).read::<i32>(0)? == 107 {
        return read(data, &shape::V107);
    }
    // Records of the wrong size still read as something, often as strips
    // without indices, so the first shape that adds up wins.
    [shape::V7, shape::V7_TOPOLOGY]
        .iter()
        .find_map(|&sh| read(data, &Shape { strict: true, ..sh }).ok())
        .map_or_else(|| read(data, &shape::V7), Ok)
}

fn read(data: &[u8], sh: &Shape) -> Result<Vtx> {
    let r = Source::new(data);
    let checksum = r.read(16)?;
    let parts = table(&r, 0, r.read(28)?, r.read(32)?, 8)?;
    let body_parts = parts
        .into_iter()
        .map(|at| tree::body_part(&r, at, sh))
        .collect::<Result<_>>()?;
    Ok(Vtx {
        checksum,
        body_parts,
    })
}
