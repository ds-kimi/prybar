//! The parts of a glTF document that say what a surface looks like.

use std::collections::HashMap;

use serde::Deserialize;

#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Material {
    pub name: String,
    pub pbr_metallic_roughness: Pbr,
    pub normal_texture: Option<TextureRef>,
    pub occlusion_texture: Option<TextureRef>,
    pub emissive_texture: Option<TextureRef>,
    /// `OPAQUE` when absent.
    pub alpha_mode: Option<String>,
    pub alpha_cutoff: Option<f32>,
    pub double_sided: bool,
    pub emissive_factor: [f32; 3],
    pub extensions: MaterialExtensions,
}

#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct MaterialExtensions {
    #[serde(rename = "KHR_materials_unlit")]
    pub unlit: Option<serde_json::Value>,
}

#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Pbr {
    pub base_color_factor: Option<[f32; 4]>,
    pub base_color_texture: Option<TextureRef>,
    pub metallic_roughness_texture: Option<TextureRef>,
}

/// A texture, which UV set it uses, and how it is moved.
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TextureRef {
    pub index: usize,
    pub tex_coord: usize,
    /// Strength of a normal map.
    pub scale: Option<f32>,
    pub extensions: TextureExtensions,
}

#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct TextureExtensions {
    #[serde(rename = "KHR_texture_transform")]
    pub transform: Option<TextureTransform>,
}

#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TextureTransform {
    pub offset: [f64; 2],
    pub rotation: f64,
    pub scale: Option<[f64; 2]>,
    /// Over [`TextureRef::tex_coord`].
    pub tex_coord: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Texture {
    /// Absent when only an extension (WebP, KTX2) holds the picture.
    pub source: Option<usize>,
    pub sampler: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Sampler {
    pub mag_filter: Option<u32>,
    pub wrap_s: Option<u32>,
    pub wrap_t: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Image {
    pub name: String,
    pub uri: Option<String>,
    pub buffer_view: Option<usize>,
}

/// `KHR_materials_variants` on the document.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RootExtensions {
    #[serde(rename = "KHR_materials_variants")]
    pub variants: Variants,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Variants {
    pub variants: Vec<Variant>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Variant {
    pub name: String,
}

/// `KHR_materials_variants` on a primitive.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PrimitiveExtensions {
    #[serde(rename = "KHR_materials_variants")]
    pub variants: Mappings,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Mappings {
    pub mappings: Vec<Mapping>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Mapping {
    pub material: Option<usize>,
    pub variants: Vec<usize>,
}

impl Mappings {
    /// The material each variant puts on the primitive.
    pub fn worn(&self) -> HashMap<usize, Option<usize>> {
        let each = |m: &Mapping| (m.material, m.variants.clone());
        let all = self.mappings.iter().map(each);
        all.flat_map(|(m, list)| list.into_iter().map(move |v| (v, m)))
            .collect()
    }
}
