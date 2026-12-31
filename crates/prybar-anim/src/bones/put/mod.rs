//! One entry of a spec put into the model.

mod above;
mod push;
mod row;
mod torn;

use glam::DVec3;
use prybar_mdl::ir::ModelIr;

use super::after::attachments;
use super::mesh::{place, taken, At, Shapes};
use super::NewBone;
use crate::Error;
use row::Row;

/// Makes the bone or the row `b` and gives it its vertices.
pub fn bone(
    ir: &mut ModelIr,
    shapes: &Shapes,
    (at, b): (&str, &NewBone),
    warnings: &mut Vec<String>,
) -> Result<(), Error> {
    let vertices = taken(ir, shapes, at, b)?;
    let vertex = |&[p, m, v]: &At| place(&ir.body_parts[p].models[m].vertices[v]);
    let places: Vec<DVec3> = vertices.iter().map(vertex).collect();
    let flat = || Error::spec(at, "what it takes has no length that way, a row needs some");
    let row = b.chain.map(|n| Row::new(b, n, &places).ok_or_else(flat));
    let row = row.transpose()?;
    let joints = match &row {
        Some(r) => r.joints.clone(),
        None => vec![b.pivot.map_or_else(|| edge(b, &places), DVec3::from)],
    };
    let first = ir.bones.len();
    let parent = above::above(ir, (at, b), &vertices)?;
    hang(ir, (at, b), parent, &joints)?;
    torn::torn(ir, (at, b), &vertices, warnings);
    for (&[p, m, v], &place) in vertices.iter().zip(&places) {
        let weights = row
            .as_ref()
            .map_or([(0, 1.0), (0, 0.0)], |r| r.weights(place));
        let used = weights.iter().filter(|w| w.1 > 1e-4);
        ir.body_parts[p].models[m].vertices[v].weights =
            used.map(|w| ((first + w.0) as u8, w.1 as f32)).collect();
    }
    attachments(ir, (at, b), &joints)
}

/// The bones at `joints`, each on the one before it.
fn hang(
    ir: &mut ModelIr,
    (at, b): (&str, &NewBone),
    mut parent: usize,
    joints: &[DVec3],
) -> Result<(), Error> {
    for (i, &joint) in joints.iter().enumerate() {
        let name = match b.chain {
            Some(_) => format!("{}{}", b.name, i + 1),
            None => b.name.clone(),
        };
        if ir.bones.iter().any(|o| o.name.eq_ignore_ascii_case(&name)) {
            let why = format!("there is a bone {name:?} already");
            return Err(Error::spec(format!("{at}.name"), why));
        }
        parent = push::push(ir, name, parent, joint);
    }
    Ok(())
}

/// The sides `b` names of the box around `places`, else its middle.
fn edge(b: &NewBone, places: &[DVec3]) -> DVec3 {
    let (min, max) = bounds(places.iter().copied());
    let side = |i: usize| b.edge.iter().rev().map(|a| a.0[i]).find(|a| a.abs() > 1e-6);
    DVec3::from_array([0, 1, 2].map(|i| match side(i) {
        Some(way) if way > 0.0 => max[i],
        Some(_) => min[i],
        None => (min[i] + max[i]) / 2.0,
    }))
}

/// The least and the greatest of `all`, by axis.
pub fn bounds(all: impl Iterator<Item = DVec3>) -> (DVec3, DVec3) {
    let none = (DVec3::INFINITY, DVec3::NEG_INFINITY);
    all.fold(none, |(a, b), p| (a.min(p), b.max(p)))
}
