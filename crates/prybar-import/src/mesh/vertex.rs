use glam::{DMat3, DMat4, DVec3};
use prybar_mdl::ir::Vertex;

use super::uv::Uv;
use super::{weights, Context};
use crate::flex::{Move, Target};
use crate::read::{Accessor, Primitive};
use crate::Error;

/// How a node's mesh lands in the model.
pub struct Placement<'a> {
    /// Mesh space to Source space.
    pub matrix: DMat4,
    /// Bones of the skin's joints; `None` without a skin.
    pub joints: Option<&'a [Option<u8>]>,
    /// The bone that holds what no weight does.
    pub fallback: u8,
}

/// The vertex data of one primitive.
pub struct Source<'a> {
    pub position: Accessor<'a>,
    pub normal: Option<Accessor<'a>>,
    uv: Uv<'a>,
    sets: Vec<(Accessor<'a>, Accessor<'a>)>,
    /// The shape keys that move it.
    pub flexes: Vec<Target<'a>>,
    /// Takes normals along with [`Placement::matrix`].
    turn: DMat3,
}

impl<'a> Source<'a> {
    pub fn open(
        cx: &Context<'a>,
        (prim, slot, flexes): (&Primitive, usize, &[u16]),
        place: &Placement<'_>,
    ) -> Result<Self, Error> {
        let get = |name: &str, kind: &str| {
            let index = prim.attributes.get(name);
            index.map(|&i| Accessor::open(cx.doc, i, kind)).transpose()
        };
        let position = get("POSITION", "VEC3")?;
        let sets = match place.joints {
            Some(_) => weights::sets(cx.doc, prim)?,
            None => Vec::new(),
        };
        let targets = flexes.iter().copied().zip(&prim.targets);
        let targets = targets.map(|t| Target::open(cx.doc, t));
        Ok(Source {
            position: position.ok_or_else(|| Error::invalid("it has no positions"))?,
            normal: get("NORMAL", "VEC3")?,
            uv: Uv::open(cx.doc, prim, cx.slots.placing(slot))?,
            sets,
            flexes: targets
                .filter_map(Result::transpose)
                .collect::<Result<_, _>>()?,
            turn: DMat3::from_mat4(place.matrix).inverse().transpose(),
        })
    }

    /// Vertex `i` in Source space; `flat` is its normal when the file
    /// has none. `None` when `i` is out of range or a value is broken.
    pub fn vertex(
        &self,
        cx: &mut Context<'_>,
        i: usize,
        (place, flat): (&Placement<'_>, DVec3),
    ) -> Option<Vertex> {
        let position = self.point(i, place)?.as_vec3();
        let normal = match &self.normal {
            Some(normals) => self.turn * DVec3::from_slice(&normals.get(i)?),
            None => flat,
        };
        let normal = normal.try_normalize().unwrap_or(flat);
        let uv = self.uv.get(i)?;
        let bones = (place.joints.unwrap_or(&[]), place.fallback);
        let weights = match place.joints {
            Some(_) => weights::vertex(cx, &self.sets, i, bones)?,
            None => vec![(place.fallback, 1.0)],
        };
        let whole = position.is_finite() && uv.iter().all(|c| c.is_finite());
        whole.then(|| Vertex {
            position: position.to_array(),
            normal: normal.as_vec3().to_array(),
            uv,
            weights,
        })
    }

    /// What each shape key adds to vertex `i`, which became `to`.
    pub fn moves(&self, i: usize, to: &Vertex, place: &Placement<'_>) -> Option<Vec<Move>> {
        let normal = match &self.normal {
            Some(normals) if !self.flexes.is_empty() => Some(DVec3::from_slice(&normals.get(i)?)),
            _ => None,
        };
        let turns = (DMat3::from_mat4(place.matrix), self.turn);
        let mut out = Vec::new();
        for flex in &self.flexes {
            out.extend(flex.at(i, to, (turns, normal))?);
        }
        Some(out)
    }

    /// Position `i` in Source space.
    pub fn point(&self, i: usize, place: &Placement<'_>) -> Option<DVec3> {
        let p = DVec3::from_slice(&self.position.get(i)?);
        Some(place.matrix.transform_point3(p))
    }
}
