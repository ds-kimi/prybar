//! What a model's materials look like, reduced to what the glTF writer
//! and the renderer can show, and the lookup that answers it.

use prybar_mdl::ir::ModelIr;

/// How a material's alpha is used, from `$translucent` / `$alphatest`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Alpha {
    #[default]
    Opaque,
    /// Cut out below the cutoff (`$alphatestreference`, 0.5 by default).
    Mask(f32),
    Blend,
}

/// What a material's VMT says, reduced to what glTF and the renderer
/// can show.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialInfo {
    /// `$basetexture`, an engine path under `materials/` without extension.
    pub base: Option<String>,
    /// `$bumpmap` (or `$normalmap`), same form.
    pub bump: Option<String>,
    /// The iris an eye shader projects onto the mesh; see [`crate::eye`].
    pub iris: Option<Iris>,
    pub alpha: Alpha,
    /// `$nocull`: both faces are drawn.
    pub double_sided: bool,
    /// What the VMT asks for that glTF cannot show, for the export notes.
    pub notes: Vec<String>,
    /// Problems finding the material itself (a broken patch chain), worth
    /// telling whatever it is drawn with.
    pub lookup: Vec<String>,
}

/// `$iris` of an `Eyes` or `EyeRefract` material.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Iris {
    /// Same form as [`MaterialInfo::base`].
    pub path: String,
    /// `EyeRefract`: the iris texture is the whole eye, white included.
    pub refract: bool,
}

/// Where materials and textures come from. The writers stay free of file
/// and package access: `prybar-service` implements this over the same
/// search the viewport uses, tests over a map.
pub trait Textures {
    /// The VMT facts of model material `index`, or why it is missing as
    /// a sentence naming the material (shown to the user as is).
    fn material(&mut self, ir: &ModelIr, index: usize) -> Result<MaterialInfo, String>;
    /// The `.vtf` bytes of `path` (as in [`MaterialInfo::base`]), or why
    /// they could not be read (`not found`, a package error).
    fn vtf(&mut self, path: &str) -> Result<Vec<u8>, String>;
}

/// No lookup at all: every material is drawn with the missing checker.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoTextures;

impl Textures for NoTextures {
    fn material(&mut self, _ir: &ModelIr, _index: usize) -> Result<MaterialInfo, String> {
        // One note for the whole export: the notes are deduplicated.
        Err("Materials were not looked up".into())
    }

    fn vtf(&mut self, _path: &str) -> Result<Vec<u8>, String> {
        Err("not found".into())
    }
}
