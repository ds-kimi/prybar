//! What each drawn material looks like: its decoded base texture (or
//! the missing checker) and alpha mode, plus the report lines saying
//! which were found.

mod key;
mod plain;
mod texture;

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use prybar_mdl::ir::ModelIr;
use prybar_scene::material::{Alpha, Textures};
use prybar_scene::mesh::Scene;

pub use texture::{checker, Texture};

use crate::report::{MaterialReport, MaterialStatus};

/// Bytes of decoded textures kept at once; past it textures fall back
/// to the checker so a model naming thousands of materials cannot
/// exhaust memory.
const MAX_TEXTURE_BYTES: usize = 256 << 20;

#[derive(Debug, Clone, Default)]
pub struct Surface {
    /// `None` draws the missing checker.
    pub texture: Option<Arc<Texture>>,
    pub alpha: Alpha,
}

#[derive(Debug, Default)]
pub struct Surfaces {
    /// Model material index -> surface.
    pub by_material: HashMap<usize, Surface>,
    pub materials: Vec<MaterialReport>,
    pub notes: Vec<String>,
}

struct Loader<'a> {
    src: &'a mut dyn Textures,
    cache: HashMap<String, Result<Arc<Texture>, String>>,
    bytes: usize,
    out: Surfaces,
}

/// Looks up every material the scene's parts use, in index order so the
/// report and notes come out the same on every run.
pub fn load(ir: &ModelIr, scene: &Scene, src: &mut dyn Textures) -> Surfaces {
    let used: BTreeSet<usize> = scene.parts.iter().map(|p| p.material).collect();
    let mut l = Loader {
        src,
        cache: HashMap::new(),
        bytes: 0,
        out: Surfaces::default(),
    };
    for m in used {
        l.material(ir, m);
    }
    let mut seen = std::collections::HashSet::new();
    l.out.notes.retain(|n| seen.insert(n.clone()));
    l.out
}

impl Loader<'_> {
    fn material(&mut self, ir: &ModelIr, m: usize) {
        let name = ir
            .materials
            .get(m)
            .map_or_else(|| format!("missing material slot {m}"), |x| x.name.clone());
        let (status, texture, surface) = match self.src.material(ir, m) {
            Err(why) => {
                self.out.notes.push(format!("{why}; drawn as a checker"));
                (MaterialStatus::MissingMaterial, None, Surface::default())
            }
            Ok(mut info) => {
                // A broken patch chain explains a wrong look here too;
                // `info.notes` are glTF limits and do not apply.
                self.out.notes.append(&mut info.lookup);
                self.base(&name, info.base, info.alpha)
            }
        };
        let index = m;
        self.out.by_material.insert(m, surface);
        let texture = texture.map(|t| format!("materials/{t}.vtf"));
        let report = MaterialReport {
            index,
            name,
            status,
            texture,
        };
        self.out.materials.push(report);
    }

    /// The surface of a found material from its `$basetexture`. A
    /// missing texture is drawn opaque: a see-through checker would hide
    /// the very gap it marks.
    fn base(
        &mut self,
        name: &str,
        base: Option<String>,
        alpha: Alpha,
    ) -> (MaterialStatus, Option<String>, Surface) {
        let Some(path) = base else {
            let why = format!("Material {name} has no base texture; drawn as a checker");
            self.out.notes.push(why);
            return (MaterialStatus::NoBaseTexture, None, Surface::default());
        };
        match self.texture(&path) {
            Ok(t) => {
                let surface = Surface {
                    texture: Some(t),
                    alpha,
                };
                (MaterialStatus::Found, Some(path), surface)
            }
            Err(why) => {
                let why = format!("Texture materials/{path}.vtf: {why}; drawn as a checker");
                self.out.notes.push(why);
                (
                    MaterialStatus::MissingTexture,
                    Some(path),
                    Surface::default(),
                )
            }
        }
    }

    /// Reads and decodes `path` once (engine paths ignore case and
    /// slash direction), within the memory budget.
    fn texture(&mut self, path: &str) -> Result<Arc<Texture>, String> {
        let key = key::of(path);
        if let Some(t) = self.cache.get(&key) {
            return t.clone();
        }
        let t = if self.bytes >= MAX_TEXTURE_BYTES {
            Err("skipped, the render's textures passed their memory cap".into())
        } else {
            self.src.vtf(path).and_then(Texture::decode).map(Arc::new)
        };
        if let Ok(t) = &t {
            self.bytes += t.bytes();
        }
        self.cache.insert(key, t.clone());
        t
    }
}
