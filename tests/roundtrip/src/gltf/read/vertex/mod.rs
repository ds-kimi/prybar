mod deform;

use super::file::Glb;
use deform::{bones, shapes};
use glam::{DMat4, DVec2, DVec3};
use serde_json::Value;
use std::collections::BTreeSet;

/// One corner's data in bind-pose world space.
#[derive(Debug, Clone, PartialEq)]
pub struct Vertex {
    pub at: DVec3,
    pub normal: DVec3,
    pub uv: DVec2,
    /// `(joint, weight)`, joints numbered in name order, adding up to 1.
    pub bones: Vec<(usize, f64)>,
    /// `(shape key, how it moves the vertex)`, only those that do.
    pub shapes: Vec<(usize, DVec3)>,
}

/// What reading a mesh needs to know about its skin.
#[derive(Clone, Copy)]
pub struct Skin<'a> {
    /// Takes stored vertices to bind-pose world space.
    pub place: DMat4,
    /// Name-order number of every joint of the skin.
    pub rank: &'a [usize],
}

/// The vertices `used` of `prim`. A primitive without UVs reads as 0.
pub fn vertices(
    glb: &Glb,
    prim: &Value,
    used: &BTreeSet<usize>,
    skin: Skin,
) -> Option<Vec<Vertex>> {
    let attrs = &prim["attributes"];
    let (at, _) = glb.numbers(&attrs["POSITION"])?;
    let (normal, _) = glb.numbers(&attrs["NORMAL"])?;
    let uv = glb.numbers(&attrs["TEXCOORD_0"]).map(|(uv, _)| uv);
    let place = skin.place;
    let bones = bones(glb, attrs, skin.rank)?;
    let shapes = shapes(glb, prim, place)?;
    let read = |&i: &usize| {
        let uv = match &uv {
            Some(uv) => DVec2::from_slice(uv.get(i * 2..i * 2 + 2)?),
            None => DVec2::ZERO,
        };
        let normal = DVec3::from_slice(normal.get(i * 3..i * 3 + 3)?);
        Some(Vertex {
            at: place.transform_point3(DVec3::from_slice(at.get(i * 3..i * 3 + 3)?)),
            normal: place.transform_vector3(normal).normalize_or_zero(),
            uv,
            bones: bones(i)?,
            shapes: shapes(i),
        })
    };
    used.iter().map(read).collect()
}
