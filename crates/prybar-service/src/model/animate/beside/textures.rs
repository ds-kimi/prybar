use crate::texture::{GltfTextures, Sources};
use prybar_gltf::{MaterialInfo, Textures};
use prybar_mdl::ModelIr;

/// The materials of two models joined: each is looked for where its own
/// model has them.
pub struct Both<'a> {
    main: GltfTextures<'a>,
    other: GltfTextures<'a>,
    ir: &'a ModelIr,
    /// The first material of the other.
    first: usize,
}

impl<'a> Both<'a> {
    pub fn new(main: &'a Sources, (other, ir, first): (&'a Sources, &'a ModelIr, usize)) -> Self {
        Self {
            main: GltfTextures { sources: main },
            other: GltfTextures { sources: other },
            ir,
            first,
        }
    }
}

impl Textures for Both<'_> {
    fn material(&mut self, ir: &ModelIr, index: usize) -> Result<MaterialInfo, String> {
        match index.checked_sub(self.first) {
            Some(own) => self.other.material(self.ir, own),
            None => self.main.material(ir, index),
        }
    }

    fn vtf(&mut self, path: &str) -> Result<Vec<u8>, String> {
        self.main.vtf(path).or_else(|_| self.other.vtf(path))
    }
}
