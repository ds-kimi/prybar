use prybar_gltf::convention::{MaterialPaths, Record};
use prybar_gltf::Alpha;

use super::image::{Images, Picture};
use super::{maps, Made};
use crate::read::{Doc, Files, Material, TextureRef};
use crate::report::ImportReport;

const CLAMP: u32 = 33071;
const NEAREST: u32 = 9728;

/// What the file says one model material looks like.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub base: Option<Map>,
    /// Multiplies `base`, or is the whole surface without one. Linear,
    /// 0 to 1; its alpha is 1 when the material is opaque.
    pub color: [f32; 4],
    pub bump: Option<Map>,
    /// How strong `bump` is; 1 is as drawn.
    pub bump_strength: f32,
    pub alpha: Alpha,
    pub double_sided: bool,
    /// The texture paths it had when prybar exported it.
    pub recorded: Option<MaterialPaths>,
    /// The material this one copies, when meshes needed two of it.
    pub copy_of: Option<String>,
}

/// An image on a surface, and how it is sampled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Map {
    /// Index into [`crate::Import::images`].
    pub image: usize,
    /// Whether the edge pixels go on past the image, across and down.
    pub clamp: [bool; 2],
    /// Hard pixels, for pixel art.
    pub nearest: bool,
}

/// How each of `made` looks, and the images they use.
pub fn looks(
    (doc, files): (&Doc, &mut dyn Files),
    made: &[Made],
    record: Option<&Record>,
    report: &mut ImportReport,
) -> (Vec<Look>, Vec<Picture>) {
    maps::unread(doc, made, record, report);
    let mut images = Images::new(doc, files);
    let none = Material::default();
    let look = |m: &Made| {
        let source = m.source.map_or(&none, |i| &doc.gltf.materials[i]);
        let name = m.copy_of.as_ref().unwrap_or(&m.name);
        let recorded = record.and_then(|r| r.materials.get(name)).cloned();
        Look {
            copy_of: m.copy_of.clone(),
            ..look(source, recorded, &mut images)
        }
    };
    let looks = made.iter().map(look).collect();
    (looks, images.list)
}

fn look(m: &Material, recorded: Option<MaterialPaths>, images: &mut Images<'_>) -> Look {
    let alpha = match m.alpha_mode.as_deref() {
        Some("BLEND") => Alpha::Blend,
        // A cutoff of 0 cuts nothing, and Source would read it as unset.
        Some("MASK") => match m.alpha_cutoff.unwrap_or(0.5) {
            c if c > 0.0 => Alpha::Mask(c.min(1.0)),
            _ => Alpha::Opaque,
        },
        _ => Alpha::Opaque,
    };
    let pbr = &m.pbr_metallic_roughness;
    let mut color = pbr.base_color_factor.unwrap_or([1.0; 4]);
    color = color.map(|c| c.clamp(0.0, 1.0));
    if alpha == Alpha::Opaque {
        color[3] = 1.0;
    }
    let strength = m.normal_texture.as_ref().and_then(|n| n.scale);
    let mut map = |t: &Option<TextureRef>| t.as_ref().map(|t| map(t, images));
    Look {
        base: map(&pbr.base_color_texture),
        color,
        bump: map(&m.normal_texture),
        bump_strength: strength.unwrap_or(1.0),
        alpha,
        double_sided: m.double_sided,
        recorded,
        copy_of: None,
    }
}

fn map(texture: &TextureRef, images: &mut Images<'_>) -> Map {
    let gltf = &images.doc.gltf;
    let texture = gltf.textures.get(texture.index);
    let sampler = texture.and_then(|t| gltf.samplers.get(t.sampler?));
    let wrap = sampler.map_or([None; 2], |s| [s.wrap_s, s.wrap_t]);
    Map {
        image: images.get(texture.and_then(|t| t.source)),
        clamp: wrap.map(|w| w == Some(CLAMP)),
        nearest: sampler.is_some_and(|s| s.mag_filter == Some(NEAREST)),
    }
}
