use prybar_mdl::ir::{BodyPart, SubModel};
use prybar_mdl::ModelIr;

/// Puts the body parts and materials of `other` into `ir`, whose bones from
/// `first` on are those of `other`.
pub fn meshes(ir: &mut ModelIr, other: &ModelIr, first: usize) {
    let slots = slots(ir);
    let materials = ir.materials.len();
    let theirs = self::slots(other);
    let own: Vec<u16> = (0..slots).map(|s| s as u16).collect();
    if ir.skins.is_empty() {
        ir.skins.push(Vec::new());
    }
    for row in &mut ir.skins {
        let known = row.len().min(slots);
        row.truncate(slots);
        row.extend(&own[known..]);
        row.extend((0..theirs).map(|s| {
            let skin = other.skins.first().and_then(|r| r.get(s));
            (skin.map_or(s, |m| usize::from(*m)) + materials) as u16
        }));
    }
    ir.materials.extend(other.materials.iter().cloned());
    let part = |p: &BodyPart| {
        let models = p.models.iter().map(|m| model(m, (first, slots)));
        BodyPart {
            name: format!("other:{}", p.name),
            base: p.base,
            models: models.collect(),
        }
    };
    ir.body_parts.extend(other.body_parts.iter().map(part));
}

/// Material slots meshes can name.
fn slots(ir: &ModelIr) -> usize {
    let row = ir.skins.iter().map(Vec::len).max();
    row.unwrap_or(0).max(ir.materials.len())
}

fn model(m: &SubModel, (bones, slots): (usize, usize)) -> SubModel {
    let mut m = m.clone();
    for mesh in &mut m.meshes {
        mesh.material = mesh.material.max(0).saturating_add(slots as i32);
    }
    let weights = m.vertices.iter_mut().flat_map(|v| &mut v.weights);
    for (bone, _) in weights {
        *bone = u8::try_from(usize::from(*bone) + bones).unwrap_or(u8::MAX);
    }
    m
}
