//! The texture source of the glTF writer: the same material search as
//! the viewport, so an export shows what the preview shows.

use prybar_gltf::{Alpha, MaterialInfo, Textures};
use prybar_mdl::ir::ModelIr;

use super::{lookup, normalize, vmt, Sources};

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
        let mut texts = vec![text];
        if let Some(inc) = vmt::value(&texts[0], "include") {
            let path = format!(
                "materials/{}.vmt",
                normalize(&inc).trim_start_matches("materials/")
            );
            if let Ok(Some(f)) = self.sources.read(&path) {
                texts.push(String::from_utf8_lossy(&f.bytes).into_owned());
            }
        }
        Ok(info(name, &texts))
    }

    fn vtf(&mut self, path: &str) -> Option<Vec<u8>> {
        let file = format!("materials/{}.vtf", normalize(path));
        self.sources.read(&file).ok().flatten().map(|f| f.bytes)
    }
}

/// Reads the keys from the material, then from the one it patches.
/// `$iris` stands in for eyes, whose shader has no base texture.
/// Self-shadowed bump maps and additive blending have no glTF form:
/// they are left out with a note rather than shown wrong.
fn info(name: &str, texts: &[String]) -> MaterialInfo {
    let get = |k: &str| texts.iter().find_map(|t| vmt::value(t, k));
    // The patch comes first, so its own `$translucent 0` wins.
    let on = |k: &str| get(k).is_some_and(|v| v.trim() != "0");
    let tex = |keys: &[&str]| keys.iter().find_map(|&k| get(k)).map(|v| normalize(&v));
    let mut notes = Vec::new();
    let mut bump = tex(&["$bumpmap", "$normalmap"]);
    if bump.is_some() && on("$ssbump") {
        bump = None;
        notes.push(format!(
            "Material {name}: $ssbump is not a normal map; left out"
        ));
    }
    if on("$additive") && !on("$translucent") {
        notes.push(format!(
            "Material {name}: additive blending has no glTF form; drawn opaque"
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
    let on = |k: &str| get(k).is_some_and(|v| v.trim() != "0");
    if on("$translucent") {
        Alpha::Blend
    } else if on("$alphatest") {
        let cutoff = get("$alphatestreference").and_then(|v| v.trim().parse().ok());
        Alpha::Mask(cutoff.unwrap_or(0.5))
    } else {
        Alpha::Opaque
    }
}
