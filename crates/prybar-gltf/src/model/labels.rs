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
