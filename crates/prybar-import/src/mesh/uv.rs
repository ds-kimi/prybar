use glam::DAffine2;

use crate::read::{Accessor, Doc, Primitive, TextureRef};
use crate::Error;

/// The texture coordinates of a primitive as its base color texture uses
/// them: Source has one UV set and no per-material transform, so both
/// are applied here.
pub struct Uv<'a> {
    set: Option<Accessor<'a>>,
    transform: DAffine2,
}

impl<'a> Uv<'a> {
    /// `texture` is the one the UVs follow, of the material in skin 0.
    pub fn open(
        doc: &'a Doc,
        prim: &Primitive,
        texture: Option<&TextureRef>,
    ) -> Result<Self, Error> {
        let (n, transform) = placed(texture);
        let set = prim.attributes.get(&format!("TEXCOORD_{n}"));
        let set = set.map(|&i| Accessor::open(doc, i, "VEC2"));
        Ok(Uv {
            set: set.transpose()?,
            transform,
        })
    }

    /// The coordinates of vertex `i`; zero without a set.
    pub fn get(&self, i: usize) -> Option<[f32; 2]> {
        let Some(set) = &self.set else {
            return Some([0.0; 2]);
        };
        let [u, v, ..] = set.get(i)?;
        let uv = self.transform.transform_point2([u, v].into());
        Some(uv.as_vec2().to_array())
    }
}

/// The UV set and transform of `KHR_texture_transform`: scale, then a
/// turn that is counter-clockwise on the image (V grows down), then move.
/// Without a texture it is the first set, as it is.
pub fn placed(texture: Option<&TextureRef>) -> (usize, DAffine2) {
    let Some(texture) = texture else {
        return (0, DAffine2::IDENTITY);
    };
    let Some(t) = &texture.extensions.transform else {
        return (texture.tex_coord, DAffine2::IDENTITY);
    };
    let scale = t.scale.unwrap_or([1.0; 2]);
    let place = DAffine2::from_scale_angle_translation(scale.into(), -t.rotation, t.offset.into());
    (t.tex_coord.unwrap_or(texture.tex_coord), place)
}
