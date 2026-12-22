use prybar_gltf::convention::Record;
use prybar_mdl::ir::BodyPart;

use crate::limits::{self, MAX_BODY_PARTS, MAX_MATERIALS, MAX_VERTICES};
use crate::mesh::{self, Context};
use crate::{body, Error};

/// Every body part of the file, read and checked against the limits.
pub fn parts(cx: &mut Context<'_>, record: Option<&Record>) -> Result<Vec<BodyPart>, Error> {
    let found = body::collect(&cx.doc.gltf, cx.tree, record, &cx.skeleton.of_node);
    let mut choices = found.iter().flat_map(|p| &p.choices);
    if choices.all(|c| c.levels.is_empty()) {
        return Err(Error::invalid("The file has no mesh in its scene"));
    }
    let count = ("body parts", found.len(), MAX_BODY_PARTS);
    let advice = "Join objects that never change separately (Ctrl+J in Blender).";
    limits::check(cx.report, count, advice)?;
    let (mut out, mut base) = (Vec::new(), 1i32);
    for part in found {
        let mut models = Vec::new();
        for choice in &part.choices {
            models.push(mesh::build(cx, &part.name, choice, record)?);
        }
        let choices = i32::try_from(models.len()).unwrap_or(i32::MAX);
        out.push(BodyPart {
            name: part.name,
            base,
            models,
        });
        base = base.saturating_mul(choices.max(1));
    }
    totals(cx, &out)?;
    Ok(out)
}

/// The limits only known once everything is read, and what was changed.
fn totals(cx: &mut Context<'_>, parts: &[BodyPart]) -> Result<(), Error> {
    let count = ("materials", cx.materials.len(), MAX_MATERIALS);
    limits::check(cx.report, count, "Merge materials that share a texture.")?;
    let models = parts.iter().flat_map(|p| &p.models);
    let most = models.map(|m| m.vertices.len()).max().unwrap_or(0);
    let count = ("vertices in one body group choice", most, MAX_VERTICES);
    limits::check(cx.report, count, "")?;
    if cx.trimmed > 0 {
        cx.report.fixes.push(format!(
            "{} vertices had more than 3 bones, the most Source blends: the 3 heaviest were kept",
            cx.trimmed
        ));
    }
    if cx.loose > 0 {
        cx.report.fixes.push(format!(
            "{} vertices had no bone weight and follow the bone their mesh hangs from",
            cx.loose
        ));
    }
    Ok(())
}
