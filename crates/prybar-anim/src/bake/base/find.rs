use prybar_mdl::ir::{Animation, ModelIr};
use prybar_scene::pose;

use crate::spec::hint;
use crate::Error;

/// A sequence that can stand on its own, and what it plays.
pub fn find<'a>(ir: &'a ModelIr, at: &str, name: &str) -> Result<(usize, &'a Animation), Error> {
    let fail = |why: String| Error::spec(at, why);
    let names = || ir.sequences.iter().map(|s| s.name.as_str());
    let seq = names().position(|n| n.eq_ignore_ascii_case(name));
    let missing = || format!("the model has no sequence {name:?}.{}", hint(name, names()));
    let seq = seq.ok_or_else(|| fail(missing()))?;
    if pose::layer(ir, seq).is_some() {
        let why = "is a layer the game adds onto another pose, not a pose of its own";
        return Err(fail(format!("{name:?} {why}")));
    }
    let anim = pose::animation(ir, seq).filter(|a| !a.frames.is_empty());
    let empty = || {
        fail(format!(
            "{name:?} has no frames here: its .ani file is missing"
        ))
    };
    Ok((seq, anim.ok_or_else(empty)?))
}
