use prybar_mdl::ir::ModelIr;

use crate::bones::{mesh::At, NewBone};
use crate::spec::hint;
use crate::Error;

/// The bone it hangs on.
pub fn above(ir: &ModelIr, (at, b): (&str, &NewBone), vertices: &[At]) -> Result<usize, Error> {
    if let Some(name) = &b.parent {
        let found = ir
            .bones
            .iter()
            .position(|o| o.name.eq_ignore_ascii_case(name));
        let known = ir.bones.iter().map(|o| o.name.as_str());
        let why = || format!("the model has no bone {name:?}.{}", hint(name, known));
        return found.ok_or_else(|| Error::spec(format!("{at}.parent"), why()));
    }
    let mut moved = vec![0.0; ir.bones.len()];
    for &[p, m, v] in vertices {
        for &(bone, w) in &ir.body_parts[p].models[m].vertices[v].weights {
            if let Some(sum) = moved.get_mut(usize::from(bone)).filter(|_| w.is_finite()) {
                *sum += f64::from(w);
            }
        }
    }
    // The first of equals, so the root when nothing says more.
    let most = moved
        .iter()
        .enumerate()
        .rev()
        .max_by(|a, b| a.1.total_cmp(b.1));
    Ok(most.map_or(0, |m| m.0))
}
