//! Whether two files paint their materials the same.

use super::read::{at, name, Glb};
use crate::picture;
use serde_json::Value;

/// Differences between the materials of the same name in `sent` and
/// `back`: alpha, sides, and every pixel of their textures.
pub fn diff(sent: &Glb, back: &Glb) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for a in sent.list("materials") {
        let same = |b: &&Value| name(b).eq_ignore_ascii_case(&name(a));
        let Some(b) = back.list("materials").iter().find(same) else {
            out.push(format!("material {} is gone", name(a)));
            continue;
        };
        for key in ["alphaMode", "alphaCutoff", "doubleSided"] {
            if a[key] != b[key] {
                out.push(format!("{} {key}: {} -> {}", name(a), a[key], b[key]));
            }
        }
        let base = |m: &Value| m["pbrMetallicRoughness"]["baseColorTexture"].clone();
        let bump = |m: &Value| m["normalTexture"].clone();
        let pairs = [("color", base(a), base(b)), ("normal", bump(a), bump(b))];
        for (what, x, y) in pairs {
            let share = match (image(sent, &x), image(back, &y)) {
                (None, None) => continue,
                (Some(x), Some(y)) => picture::diff(x, y, true)?,
                _ => 1.0,
            };
            if share > picture::LIMIT {
                let share = share * 100.0;
                out.push(format!("{} {what}: {share:.2}% of pixels changed", name(a)));
            }
        }
    }
    Ok(out)
}

/// The embedded PNG a texture reference leads to.
fn image<'a>(glb: &'a Glb, texture: &Value) -> Option<&'a [u8]> {
    let texture = glb.list("textures").get(at(&texture["index"])?)?;
    let image = glb.list("images").get(at(&texture["source"])?)?;
    let view = glb.list("bufferViews").get(at(&image["bufferView"])?)?;
    let from = at(&view["byteOffset"]).unwrap_or(0);
    glb.bin.get(from..from + at(&view["byteLength"])?)
}
