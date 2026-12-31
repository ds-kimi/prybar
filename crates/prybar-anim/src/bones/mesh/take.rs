use glam::DVec3;
use prybar_mdl::ir::ModelIr;

use super::vertex::{material, place};
use super::{Shape, Shapes};
use crate::bones::{NewBone, Take};
use crate::spec::hint;
use crate::Error;

/// A vertex: body part, choice, number.
pub type At = [usize; 3];

/// The vertices `b` moves.
pub fn taken(ir: &ModelIr, shapes: &Shapes, at: &str, b: &NewBone) -> Result<Vec<At>, Error> {
    let mut hit = vec![false; b.take.len()];
    let mut out = Vec::new();
    for s in &shapes.all {
        for v in 0..s.piece.len() {
            let mut any = b.take.is_empty();
            for (t, hit) in b.take.iter().zip(&mut hit) {
                let yes = matches(ir, s, v, t);
                *hit |= yes;
                any |= yes;
            }
            if any {
                out.push([s.part, s.model, v]);
            }
        }
    }
    if let Some(i) = hit.iter().position(|h| !h) {
        let why = format!("no vertex is that.{}", known(ir, shapes, &b.take[i]));
        return Err(Error::spec(format!("{at}.take[{i}]"), why));
    }
    match out.is_empty() {
        true => Err(Error::Model("The model has no mesh to move".into())),
        false => Ok(out),
    }
}

fn matches(ir: &ModelIr, s: &Shape, v: usize, t: &Take) -> bool {
    let part = &ir.body_parts[s.part];
    let model = &part.models[s.model];
    let is = |want: &Option<String>, name: &str| {
        want.as_ref().is_none_or(|w| w.eq_ignore_ascii_case(name))
    };
    let inside = |[a, b]: [[f64; 3]; 2]| {
        let (a, b, p) = (DVec3::from(a), DVec3::from(b), place(&model.vertices[v]));
        p.cmpge(a.min(b)).all() && p.cmple(a.max(b)).all()
    };
    t.pieces
        .as_ref()
        .is_none_or(|p| p.contains(&s.piece[v]) && s.piece[v] != 0)
        && is(&t.part, &part.name)
        && is(&t.model, &model.name)
        && (t.material.is_none() || is(&t.material, material(ir, model, s.mesh[v]).unwrap_or("")))
        && t.within.is_none_or(inside)
}

/// What there is instead of what `t` names.
fn known(ir: &ModelIr, shapes: &Shapes, t: &Take) -> String {
    let count = shapes.triangles.len();
    let parts = ir.body_parts.iter();
    let models = parts
        .clone()
        .flat_map(|p| &p.models)
        .map(|m| m.name.as_str());
    let missing = |want: &Option<String>, all: Vec<&str>| {
        let want = want.as_deref()?;
        let has = all.iter().any(|a| a.eq_ignore_ascii_case(want));
        (!has).then(|| hint(want, all))
    };
    if t.pieces.iter().flatten().any(|&p| p == 0 || p > count) {
        return format!(" The pieces are 1 to {count}.");
    }
    missing(
        &t.material,
        ir.materials.iter().map(|m| m.name.as_str()).collect(),
    )
    .or_else(|| missing(&t.part, parts.map(|p| p.name.as_str()).collect()))
    .or_else(|| missing(&t.model, models.collect()))
    .unwrap_or_else(|| " Everything in one entry must be true; entries add up.".into())
}
