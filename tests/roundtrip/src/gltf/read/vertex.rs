use super::file::Glb;
use glam::{DMat4, DVec2, DVec3};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

/// One corner's data in bind-pose world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub at: DVec3,
    pub normal: DVec3,
    pub uv: DVec2,
    /// Every triangle here has a twin facing the other way: Blender has
    /// no face direction to store a normal against and makes up its own.
    pub sheet: bool,
}

/// The vertices `used` of `prim`. A primitive without UVs reads as 0.
pub fn vertices(
    glb: &Glb,
    prim: &Value,
    used: &BTreeSet<usize>,
    place: DMat4,
) -> Option<Vec<Vertex>> {
    let attrs = &prim["attributes"];
    let (at, _) = glb.numbers(&attrs["POSITION"])?;
    let (normal, _) = glb.numbers(&attrs["NORMAL"])?;
    let uv = glb.numbers(&attrs["TEXCOORD_0"]).map(|(uv, _)| uv);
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
            sheet: false,
        })
    };
    used.iter().map(read).collect()
}

/// Sets [`Vertex::sheet`]. Twins are matched by position: a two-sided
/// triangle usually has its own vertices on each side.
pub fn mark_sheets(vertices: &mut [Vertex], triangles: &[[usize; 3]]) {
    let key = |v: &[Vertex], i: usize| v[i].at.to_array().map(f64::to_bits);
    let corners = |v: &[Vertex], t: &[usize; 3]| {
        let mut c = t.map(|i| key(v, i));
        c.sort_unstable();
        c
    };
    let mut count = HashMap::new();
    for t in triangles {
        *count.entry(corners(vertices, t)).or_insert(0) += 1;
    }
    let mut single = vec![false; vertices.len()];
    for t in triangles {
        let alone = count[&corners(vertices, t)] < 2;
        t.iter().for_each(|&i| single[i] |= alone);
    }
    for (v, single) in vertices.iter_mut().zip(single) {
        v.sheet = !single;
    }
}
