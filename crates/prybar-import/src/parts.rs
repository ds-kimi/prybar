use prybar_gltf::convention::Record;
use prybar_mdl::ir::BodyPart;

use crate::limits::{self, MAX_BODY_PARTS, MAX_MATERIALS, MAX_VERTICES};
use crate::mesh::{self, Context};
use crate::{body, Error};

/// Every body part of the file, read and checked against the limits.
pub fn parts(cx: &mut Context<'_>, record: Option<&Record>) -> Result<Vec<BodyPart>, Error> {
    let (gltf, joints) = (&cx.doc.gltf, &cx.skeleton.of_node);
    let mut found = body::collect(gltf, cx.tree, record, joints, cx.report);
    let mut choices = found.iter().flat_map(|p| &p.choices);
    if choices.all(|c| c.levels.is_empty()) {
        return Err(Error::invalid("The file has no mesh in its scene"));
    }
    let count = ("body parts", found.len(), MAX_BODY_PARTS);
    let advice = "Join objects that never change separately (Ctrl+J in Blender).";
    limits::check(cx.report, count, advice)?;
    let distances = body::distances(&mut found, record);
    let mut out = Vec::new();
    for part in found {
        let build = |c| mesh::build(cx, &part.name, c, &distances);
        let models: Result<Vec<_>, _> = part.choices.iter().map(build).collect();
        out.push(BodyPart {
            name: part.name,
            models: models?,
            base: 0,
        });
    }
    number(&mut out);
    totals(cx, &mut out)?;
    Ok(out)
}

/// Each part's step in the engine's single body value.
fn number(parts: &mut [BodyPart]) {
    let mut base = 1i32;
    for part in parts {
        part.base = base;
        base = base.saturating_mul(part.models.len().max(1) as i32);
    }
}

/// The limits only known once everything is read, and what was changed.
fn totals(cx: &mut Context<'_>, parts: &mut [BodyPart]) -> Result<(), Error> {
    let (used, slots) = cx.slots.settle(MAX_MATERIALS, cx.report);
    let models = parts.iter_mut().flat_map(|p| &mut p.models);
    for mesh in models.flat_map(|m| &mut m.meshes) {
        let slot = usize::try_from(mesh.material).ok();
        mesh.material = slot.and_then(|s| slots.get(s)).map_or(0, |&s| s as i32);
    }
    let count = ("materials", used, MAX_MATERIALS);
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
