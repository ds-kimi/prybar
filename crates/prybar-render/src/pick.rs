use prybar_mdl::ir::{ModelIr, SubModel};
use prybar_scene::mesh::Pick;

/// Rejects a skin, LOD or body group choice the model does not have,
/// rather than drawing a fallback the caller did not ask for. Returns a
/// note for each picked sub-model that has fewer LODs than asked and is
/// drawn at LOD 0, as the engine does.
pub fn check(ir: &ModelIr, p: &Pick) -> Result<Vec<String>, String> {
    let skins = ir.skins.len().max(1);
    if p.skin >= skins {
        return Err(format!(
            "Skin {} does not exist; the model has {skins}",
            p.skin
        ));
    }
    bodies(ir, &p.body)?;
    lods(ir, p)
}

/// Each body group choice names a sub-model of its part.
fn bodies(ir: &ModelIr, body: &[usize]) -> Result<(), String> {
    if body.len() > ir.body_parts.len() {
        let n = ir.body_parts.len();
        return Err(format!(
            "{} body group choices given; the model has {n} body parts",
            body.len()
        ));
    }
    for (i, (&c, part)) in body.iter().zip(&ir.body_parts).enumerate() {
        let n = part.models.len().max(1);
        if c >= n {
            return Err(format!(
                "Body part {i} ({}) has {n} choices; {c} does not exist",
                part.name
            ));
        }
    }
    Ok(())
}

/// The LOD must exist in at least one picked sub-model with geometry.
fn lods(ir: &ModelIr, p: &Pick) -> Result<Vec<String>, String> {
    let picked = ir.body_parts.iter().enumerate().filter_map(|(i, part)| {
        let c = p.body.get(i).copied().unwrap_or(0);
        part.models.get(c).map(|m| (part.name.as_str(), c, m))
    });
    let shown: Vec<(&str, usize, &SubModel)> =
        picked.filter(|(_, _, m)| !m.vertices.is_empty()).collect();
    let most = shown
        .iter()
        .map(|(_, _, m)| m.lods.len())
        .max()
        .unwrap_or(0)
        .max(1);
    if p.lod >= most {
        return Err(format!(
            "LOD {} does not exist; the picked body groups have {most}",
            p.lod
        ));
    }
    let short = shown.iter().filter(|(_, _, m)| p.lod >= m.lods.len());
    let note = |(part, c, m): &(&str, usize, &SubModel)| match m.lods.len() {
        0 => format!("Body part {part} choice {c} has no LODs; not drawn"),
        n => format!("Body part {part} choice {c} has {n} LODs; drawn at LOD 0"),
    };
    Ok(short.map(note).collect())
}
