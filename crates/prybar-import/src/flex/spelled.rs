use std::collections::{HashMap, HashSet};

use prybar_export::qc::ident;
use prybar_gltf::convention::Names;
use prybar_mdl::ModelIr;

/// Names with one key are the same flex.
pub fn key(name: &str) -> String {
    ident(name).to_lowercase()
}

/// `name` as a flex the model gets a rule for. Rules are expressions, in
/// which `-` may read as minus, and `.` or a leading digit as a number.
fn spelled(name: &str) -> String {
    let plain = ident(name).replace(['-', '.'], "_");
    match plain.starts_with(|c: char| c.is_ascii_digit()) {
        true => format!("shape_{plain}"),
        false => plain,
    }
}

/// What [`settle`] did and counted.
pub struct Settled {
    /// The shape keys that got a number.
    pub numbered: Vec<String>,
    /// See [`super::frames`].
    pub frames: usize,
}

/// Which of `theirs` each of `own` is. The same name comes first; what is
/// left may match as [`settle`] spelled it in an earlier import.
pub fn matched(own: &[String], theirs: &[String]) -> Vec<Option<usize>> {
    let mut out = vec![None; own.len()];
    let mut taken = HashSet::new();
    let loose = |name: &str| spelled(name).to_lowercase();
    for spell in [&key as &dyn Fn(&str) -> String, &loose] {
        let mut free: HashMap<String, usize> = HashMap::new();
        for (i, name) in theirs.iter().enumerate() {
            if !taken.contains(&key(name)) {
                free.entry(spell(name)).or_insert(i);
            }
        }
        for (name, at) in own.iter().zip(&mut out).filter(|(_, at)| at.is_none()) {
            *at = free.remove(&spell(name));
            taken.extend(at.map(|i| key(&theirs[i])));
        }
    }
    out
}

/// Spells the flexes past the first `known`, which are new, so that rules
/// can hold them.
pub fn settle(ir: &mut ModelIr, known: usize) -> Settled {
    let mut names = Names::default();
    let known = known.min(ir.flex_descs.len());
    let (theirs, new) = ir.flex_descs.split_at_mut(known);
    theirs.iter().for_each(|n| names.reserve(&ident(n)));
    let mut numbered = Vec::new();
    for name in new {
        let clean = spelled(name);
        let own = names.unique(&clean, "shape");
        if own != clean {
            numbered.push(format!("{name} -> {own}"));
        }
        *name = own;
    }
    Settled {
        numbered,
        frames: super::frames(ir),
    }
}
