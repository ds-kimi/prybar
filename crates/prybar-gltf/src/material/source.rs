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

/// What a material's VMT says, reduced to what glTF can show.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialInfo {
    /// `$basetexture`, an engine path under `materials/` without extension.
    pub base: Option<String>,
    /// `$bumpmap` (or `$normalmap`), same form.
    pub bump: Option<String>,
    pub alpha: Alpha,
    /// `$nocull`: both faces are drawn.
    pub double_sided: bool,
}

/// Where materials and textures come from. The writer stays free of file
/// and package access: `prybar-service` implements this over the same
/// search the viewport uses, tests over a map.
pub trait Textures {
    /// The VMT facts of model material `index`, or why it is missing
    /// (shown to the user as is).
    fn material(&mut self, ir: &ModelIr, index: usize) -> Result<MaterialInfo, String>;
    /// The `.vtf` bytes of `path` (as in [`MaterialInfo::base`]), `None`
    /// when no source holds it.
    fn vtf(&mut self, path: &str) -> Option<Vec<u8>>;
}

/// No lookup at all: every material is drawn with the missing checker.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoTextures;

impl Textures for NoTextures {
    fn material(&mut self, ir: &ModelIr, index: usize) -> Result<MaterialInfo, String> {
        let name = ir.materials.get(index).map_or("?", |m| m.name.as_str());
        Err(format!("{name}: no texture lookup was given"))
    }

    fn vtf(&mut self, _path: &str) -> Option<Vec<u8>> {
        None
    }
}
