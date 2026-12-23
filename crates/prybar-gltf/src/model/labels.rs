use prybar_mdl::ir::ModelIr;

use crate::convention::{Names, RecordedPart};

/// Names of every body part and choice as the nodes spell them: unnamed
/// ones go by their index and repeated ones (two `blank` choices) get a
/// number, so a reader can tell them apart.
pub fn labels(ir: &ModelIr) -> Vec<RecordedPart> {
    let mut parts = Names::default();
    let label = |names: &mut Names, name: &str, i: usize| names.unique(name, &i.to_string());
    let part = |(i, part): (usize, &prybar_mdl::ir::BodyPart)| {
        let mut own = Names::default();
        let models = part.models.iter().enumerate();
        RecordedPart {
            name: label(&mut parts, &part.name, i),
            choices: models.map(|(i, m)| label(&mut own, &m.name, i)).collect(),
        }
    };
    ir.body_parts.iter().enumerate().map(part).collect()
}

/// Names of the attachments as the nodes spell them; some models have
/// two of one name.
pub fn attachment_labels(ir: &ModelIr) -> Vec<String> {
    let mut names = Names::default();
    let all = ir.attachments.iter();
    all.map(|a| names.unique(&a.name, "attachment")).collect()
}

/// The distance each LOD takes over at, LOD 0 first. `$lod` is one
/// command for the whole model, so any choice that has the level knows.
pub fn switches(ir: &ModelIr) -> Vec<f32> {
    let models = || ir.body_parts.iter().flat_map(|p| &p.models);
    let switch = |l: usize| models().find_map(|m| m.lods.get(l)).map(|l| l.switch_point);
    let levels = 0..prybar_scene::mesh::lods(ir);
    let known = levels.map(|l| switch(l).filter(|x| x.is_finite()).unwrap_or(0.0));
    known.collect()
}
