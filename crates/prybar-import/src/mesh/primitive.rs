use std::collections::HashMap;

use glam::DMat3;

use super::bucket::Bucket;
use super::triangle::triangle;
use super::vertex::{Placement, Source};
use super::Context;
use crate::limits::MAX_VERTICES;
use crate::read::{Accessor, Primitive};
use crate::Error;

const TRIANGLES: u32 = 4;
const STRIP: u32 = 5;
const FAN: u32 = 6;
const BROKEN: &str = "a triangle names a missing vertex, or one with a broken number";

/// Whether `prim` holds triangles, not points or lines.
pub fn solid(prim: &Primitive) -> bool {
    (TRIANGLES..=FAN).contains(&prim.mode.unwrap_or(TRIANGLES))
}

/// Adds `prim`'s vertices to `bucket`, and gives its triangles as indices
/// into it.
pub fn triangles(
    cx: &mut Context<'_>,
    (prim, flexes): (&Primitive, &[u16]),
    place: &Placement<'_>,
    bucket: &mut Bucket,
) -> Result<Vec<[u32; 3]>, Error> {
    let source = Source::open(cx, (prim, bucket.slot, flexes), place)?;
    let to = &mut bucket.vertices;
    let indices = prim.indices.map(|i| Accessor::open(cx.doc, i, "SCALAR"));
    let indices = indices.transpose()?;
    let corner = |k: usize| match &indices {
        Some(a) => a.get(k).map(|v| v[0] as usize),
        None => Some(k),
    };
    let count = indices.as_ref().map_or(source.position.count, |a| a.count);
    let most = count.saturating_mul(3).min(source.position.count);
    cx.flexes.spend(most.saturating_mul(source.flexes.len()))?;
    let faces = faces(cx, prim, (count, place))?;
    let mut seen = HashMap::new();
    let mut out = Vec::new();
    for face in faces {
        let read = triangle(cx, (&source, place), face.map(corner), (to, &mut seen));
        out.push(read.ok_or_else(|| Error::invalid(BROKEN))?);
        // The choice will be refused; no need to read the rest first.
        if to.vertices.len() > MAX_VERTICES {
            break;
        }
    }
    Ok(out)
}

/// The corners of each triangle, out of `count`, wound for the model: a
/// mirroring placement turns them inside out. Counted against the cap.
fn faces(
    cx: &mut Context<'_>,
    prim: &Primitive,
    (count, place): (usize, &Placement<'_>),
) -> Result<impl Iterator<Item = [usize; 3]>, Error> {
    let mode = prim.mode.unwrap_or(TRIANGLES);
    let faces = match mode {
        TRIANGLES => count / 3,
        _ => count.saturating_sub(2),
    };
    cx.spend(faces.saturating_mul(3))?;
    let flip = DMat3::from_mat4(place.matrix).determinant() < 0.0;
    Ok((0..faces).map(move |face| {
        let [a, b, c] = corners(mode, face);
        if flip {
            [a, c, b]
        } else {
            [a, b, c]
        }
    }))
}

/// Which corners of the primitive make triangle `face`.
fn corners(mode: u32, face: usize) -> [usize; 3] {
    match mode {
        // Every other triangle of a strip is wound the other way.
        STRIP => [face, face + 1 + face % 2, face + 2 - face % 2],
        FAN => [face + 1, face + 2, 0],
        _ => [face * 3, face * 3 + 1, face * 3 + 2],
    }
}
