use std::collections::HashSet;

use prybar_mdl::ir::ModelIr;

use super::shapes::key;
use crate::report::some;
use crate::Import;

const SETTINGS: &str =
    "Bones, attachments, hitboxes and every setting are the QC's, whatever the file has";

/// What of the import the QC asked for.
#[derive(Default)]
pub struct Used {
    /// By part and choice.
    pub models: HashSet<(usize, usize)>,
    pub sequences: HashSet<usize>,
    pub flexes: HashSet<String>,
    pub lids: bool,
    pub physics: bool,
}

/// Says what is in the import and not in the QC: it will not be in the
/// model.
pub fn tell(import: &mut Import, used: &Used, warnings: &mut Vec<String>) {
    let mut say = |names: Vec<String>, what: &str, how: &str| {
        if !names.is_empty() {
            let names = some(&names);
            let what = format!("The QC does not name {what} {names}");
            warnings.push(format!("{what}: add {how} to have them in the model"));
        }
    };
    let ir = &import.ir;
    say(meshes(ir, used), "the meshes", "a $body or $bodygroup");
    let sequences = ir.sequences.iter().enumerate();
    let sequences = sequences.filter(|(i, _)| !used.sequences.contains(i) && !import.made_idle);
    let sequences = sequences.map(|(_, s)| s.name.clone());
    say(sequences.collect(), "the animations", "a $sequence");
    if !used.lids {
        say(
            flexes(ir, used),
            "the shape keys",
            "a $model with a flexfile",
        );
    }
    if ir.physics.is_some() && !used.physics {
        say(vec!["collision".into()], "the mesh", "a $collisionmodel");
    }
    import.report.notes.push(SETTINGS.into());
}

fn meshes(ir: &ModelIr, used: &Used) -> Vec<String> {
    let mut out = Vec::new();
    for (p, part) in ir.body_parts.iter().enumerate() {
        let each = part.models.iter().enumerate();
        let left =
            each.filter(|(m, model)| !model.lods.is_empty() && !used.models.contains(&(p, *m)));
        out.extend(left.map(|(_, model)| format!("{}/{}", part.name, model.name)));
    }
    out
}

fn flexes(ir: &ModelIr, used: &Used) -> Vec<String> {
    let models = ir.body_parts.iter().flat_map(|p| &p.models);
    let flexes = models.flat_map(|m| &m.meshes).flat_map(|m| &m.flexes);
    let moved: HashSet<i32> = flexes.map(|f| f.desc).collect();
    let each = ir.flex_descs.iter().zip(0..);
    let left = each.filter(|(n, i)| moved.contains(i) && !used.flexes.contains(&key(n)));
    left.map(|(n, _)| n.clone()).collect()
}
