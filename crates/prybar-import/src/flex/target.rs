use std::collections::HashMap;

use glam::{DMat3, DVec3};
use prybar_mdl::ir::Vertex;

use super::Move;
use crate::read::{Accessor, Doc};
use crate::Error;

/// Units and normal parts a shape key must move a vertex by to count.
/// Blender writes normals for every vertex of every key, in 16 bits.
const MOVED: f64 = 1e-4;
const BENT: f64 = 2e-3;

/// One shape key of a primitive.
pub struct Target<'a> {
    flex: u16,
    position: Option<Accessor<'a>>,
    normal: Option<Accessor<'a>>,
}

impl<'a> Target<'a> {
    /// `None` for a key that moves nothing here.
    pub fn open(
        doc: &'a Doc,
        (flex, target): (u16, &HashMap<String, usize>),
    ) -> Result<Option<Self>, Error> {
        let get = |name: &str| -> Result<Option<Accessor<'a>>, Error> {
            let index = target.get(name);
            let found = index.map(|&i| Accessor::open(doc, i, "VEC3")).transpose()?;
            Ok(found.filter(|a| !a.is_zero()))
        };
        let (position, normal) = (get("POSITION")?, get("NORMAL")?);
        let any = position.is_some() || normal.is_some();
        Ok(any.then_some(Target {
            flex,
            position,
            normal,
        }))
    }

    /// What the key adds to vertex `i`, which became `to`. `space` takes
    /// moves and normals of the mesh to Source; `normal` is the file's.
    /// The outer `None` is a missing vertex or a broken number.
    pub fn at(
        &self,
        i: usize,
        to: &Vertex,
        ((space, turn), normal): ((DMat3, DMat3), Option<DVec3>),
    ) -> Option<Option<Move>> {
        let read = |a: &Option<Accessor<'_>>| match a {
            Some(a) => a.get(i).map(|v| DVec3::from_slice(&v)),
            None => Some(DVec3::ZERO),
        };
        let (moved, bent) = (space * read(&self.position)?, read(&self.normal)?);
        let old = DVec3::from_array(to.normal.map(f64::from));
        let new = normal.and_then(|n| (turn * (n + bent)).try_normalize());
        let bent = new.map_or(DVec3::ZERO, |n| n - old);
        let bent = if bent.length() > BENT {
            bent
        } else {
            DVec3::ZERO
        };
        let position = moved.as_vec3();
        if !position.is_finite() {
            return None;
        }
        let counts = moved.length() > MOVED || bent != DVec3::ZERO;
        Some(counts.then(|| Move {
            flex: self.flex,
            position: position.to_array(),
            normal: bent.as_vec3().to_array(),
        }))
    }
}
