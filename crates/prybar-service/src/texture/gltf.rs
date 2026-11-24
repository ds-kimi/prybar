//! The texture source of the glTF writer: the same material search as
//! the viewport, so an export shows what the preview shows.

use prybar_gltf::{Alpha, MaterialInfo, Textures};
use prybar_mdl::ir::ModelIr;

use super::vmt::{self, Block};
use super::{lookup, normalize, patch, Sources};

/// Materials and VTFs from `sources` (the model's tree or package, then
/// every configured game).
pub struct GltfTextures<'a> {
    pub sources: &'a Sources,
}

impl Textures for GltfTextures<'_> {
    fn material(&mut self, ir: &ModelIr, index: usize) -> Result<MaterialInfo, String> {
        let name = ir
            .materials
            .get(index)
            .map(|m| m.name.as_str())
            .ok_or_else(|| format!("Material slot {index} is past the model's material table"))?;
        let (tried, found) = lookup::find_vmt(ir, name, self.sources);
        let Some((_, vmt)) = found else {
            return Err(format!(
                "Material {name} not found (tried {})",
                tried.join(", ")
            ));
        };
        let text = String::from_utf8_lossy(&vmt.bytes).into_owned();
        let (layers, broken) = patch::layers(text, self.sources);
        let mut info = info(name, &layers);
        if let Some(why) = broken {
            info.notes
                .push(format!("Material {name}: patched material {why}"));
        }
        Ok(info)
    }

    fn vtf(&mut self, path: &str) -> Result<Vec<u8>, String> {
        let file = format!("materials/{}.vtf", normalize(path));
        match self.sources.read(&file) {
            Ok(Some(f)) => Ok(f.bytes),
            Ok(None) => Err("not found".into()),
            Err(e) => Err(e.to_string()),
        }
    }
}

/// Reads each key from the first layer holding it (see [`patch::layers`]).
/// `$iris` stands in for eyes, whose shader has no base texture.
/// Self-shadowed bump maps and additive blending have no glTF form:
/// they are left out with a note rather than shown wrong.
fn info(name: &str, layers: &[(String, Block)]) -> MaterialInfo {
    let get = |k: &str| patch::get(layers, k);
    let on = |k: &str| get(k).is_some_and(|v| vmt::truthy(&v));
    let tex = |keys: &[&str]| keys.iter().find_map(|&k| get(k)).map(|v| normalize(&v));
    let mut notes = Vec::new();
    let mut bump = tex(&["$bumpmap", "$normalmap"]);
    if bump.is_some() && on("$ssbump") {
        bump = None;
        notes.push(format!(
            "Material {name}: $ssbump is not a normal map; left out"
        ));
    }
    if on("$additive") {
        notes.push(format!(
            "Material {name}: additive blending has no glTF form; drawn with plain alpha"
        ));
    }
    MaterialInfo {
        base: tex(&["$basetexture", "$iris"]),
        bump,
        alpha: alpha(&get),
        double_sided: on("$nocull"),
        notes,
    }
}

fn alpha(get: &dyn Fn(&str) -> Option<String>) -> Alpha {
    let on = |k: &str| get(k).is_some_and(|v| vmt::truthy(&v));
    if on("$translucent") {
        Alpha::Blend
    } else if on("$alphatest") {
        // Source ignores a reference of 0 or less and keeps its default.
        let cutoff = get("$alphatestreference").and_then(|v| v.trim().parse().ok());
        Alpha::Mask(cutoff.filter(|&c: &f32| c > 0.0).unwrap_or(0.5))
    } else {
        Alpha::Opaque
    }
}
