//! The texture source of the glTF writer: the same material search as
//! the viewport, so an export shows what the preview shows.

use prybar_gltf::{Alpha, MaterialInfo, Textures};
use prybar_mdl::ir::ModelIr;

use super::iris::iris;
use super::vmt;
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
        let (chain, broken) = patch::chain(text, self.sources);
        let mut info = info(name, &chain);
        if let Some(why) = broken {
            info.lookup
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

/// Reads each key through the patch chain (see [`patch::get`]).
/// `$iris` stands in for a base texture that an eye does not have.
/// Self-shadowed bump maps and additive blending have no glTF form:
/// they are left out with a note rather than shown wrong.
fn info(name: &str, chain: &[String]) -> MaterialInfo {
    let get = |k: &str| patch::get(chain, k);
    let on = |k: &str| get(k).is_some_and(|v| vmt::truthy(&v));
    // An empty value (`$basetexture ""`) is unset, so the next key counts.
    let tex = |keys: &[&str]| {
        keys.iter()
            .filter_map(|&k| get(k).map(|v| normalize(&v)))
            .find(|v| !v.is_empty())
    };
    let mut notes = Vec::new();
    let mut bump = tex(&["$bumpmap", "$normalmap"]);
    if bump.is_some() && on("$ssbump") {
        bump = None;
        notes.push(format!(
            "Material {name}: $ssbump is not a normal map; left out"
        ));
    }
    let alpha = alpha(&get, name, &mut notes);
    MaterialInfo {
        base: tex(&["$basetexture", "$iris"]),
        bump,
        iris: tex(&["$iris"]).and_then(|path| iris(chain, path)),
        alpha,
        double_sided: on("$nocull"),
        notes,
        lookup: Vec::new(),
    }
}

/// The alpha mode; additive blending, which glTF lacks, gets a note.
fn alpha(get: &dyn Fn(&str) -> Option<String>, name: &str, notes: &mut Vec<String>) -> Alpha {
    let on = |k: &str| get(k).is_some_and(|v| vmt::truthy(&v));
    let alpha = if on("$translucent") {
        Alpha::Blend
    } else if on("$alphatest") {
        // Source ignores a reference of 0 or less and keeps its default.
        let cutoff = get("$alphatestreference").and_then(|v| v.trim().parse().ok());
        Alpha::Mask(cutoff.filter(|&c: &f32| c > 0.0).unwrap_or(0.5))
    } else {
        Alpha::Opaque
    };
    if on("$additive") {
        let shown = if alpha == Alpha::Blend {
            "with plain alpha"
        } else {
            "opaque"
        };
        notes.push(format!(
            "Material {name}: additive blending has no glTF form; drawn {shown}"
        ));
    }
    alpha
}
