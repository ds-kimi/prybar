//! Flexes as morph targets: one target per flex desc on every mesh of a
//! body group choice that has flexes, named after the descs in
//! `mesh.extras.targetNames`, all weights 0. A target holds what
//! `prybar-scene` gives with that desc at 1 and every other at 0, so
//! stereo pairs come out as their left and right halves. glTF blends
//! targets linearly; Source's flex ramps (split and combination flexes)
//! are only exact at 0 and 1.

mod shape;

use std::collections::BTreeSet;

use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::{Scene, STRIDE};
use serde_json::{json, Value};

use crate::buffer::{Builder, MAX_ACCESSORS, MAX_BIN};

/// glTF has no limit, but importers slow to a crawl well before a
/// hostile file's desc count; real faces use a few hundred at most.
const MAX_TARGETS: usize = 1024;
/// Floats one choice may spend computing shapes (each desc copies the
/// choice's vertices once); past it the remaining descs stay empty.
const MAX_WORK: usize = 1 << 26;

/// The targets shared by every primitive of a choice, and their names.
#[derive(Debug, Clone)]
pub struct Morph {
    pub targets: Value,
    pub names: Vec<String>,
}

/// Morph targets of choice `at`, over `base` (its full vertex list, as
/// written to the shared accessors). `None` when no mesh of the choice
/// has a flex.
pub fn build(
    ir: &ModelIr,
    at: (usize, usize),
    base: &Scene,
    buf: &mut Builder,
    notes: &mut Vec<String>,
) -> Option<Morph> {
    let ((used, deltas), count) = (used(ir, at), ir.flex_descs.len().min(MAX_TARGETS));
    // glTF forbids an empty target list, and descs past the cap move
    // nothing.
    used.range(..count).next()?;
    // Each desc copies every float and walks every delta of the choice
    // once: count those, not the descs.
    let budget = MAX_WORK / base.vertices.len().saturating_add(deltas).max(1);
    // Worst case a moved desc touches every vertex: 2 index lists + 6 floats.
    let bytes = used.range(..count).count().min(budget) * (base.vertices.len() / STRIDE * 32);
    let json = buf.accessors.len().saturating_add(2 * count);
    if bytes > MAX_BIN.saturating_sub(buf.bin.len()) || json > MAX_ACCESSORS {
        notes.push("Morph targets left out: the export would get too large".into());
        return None;
    }
    let targets = targets(ir, base, (&used, count, budget), buf, notes);
    Some(Morph {
        targets,
        names: ir.flex_descs[..count].to_vec(),
    })
}

/// One target per desc below `count`; only the `used` ones get data,
/// the first `budget` of them.
fn targets(
    ir: &ModelIr,
    base: &Scene,
    (used, count, budget): (&BTreeSet<usize>, usize, usize),
    buf: &mut Builder,
    notes: &mut Vec<String>,
) -> Value {
    let verts = base.vertices.len() / STRIDE;
    let mut shapes = shape::Shapes::new(ir, base, count);
    let (mut out, mut spent) = (Vec::with_capacity(count), 0);
    for d in 0..count {
        let moved = used.contains(&d) && spent < budget;
        spent += usize::from(moved);
        out.push(shapes.target(d, moved, verts, buf));
    }
    if ir.flex_descs.len() > count {
        let all = ir.flex_descs.len();
        notes.push(format!(
            "Only the first {count} of {all} flexes were exported as morph targets"
        ));
    }
    if used.iter().filter(|&&d| d < count).count() > spent {
        notes.push("Some flexes of a very large mesh were exported as empty morph targets".into());
    }
    Value::Array(out)
}

/// Flex descs moved by the choice's flexes, as left side or partner,
/// and the number of deltas of those flexes.
fn used(ir: &ModelIr, (pi, mi): (usize, usize)) -> (BTreeSet<usize>, usize) {
    let model = ir.body_parts.get(pi).and_then(|p| p.models.get(mi));
    let meshes = model.map_or(&[][..], |m| &m.meshes);
    let flexes = meshes.iter().flat_map(|m| &m.flexes);
    let (mut out, mut deltas) = (BTreeSet::new(), 0usize);
    for f in flexes.filter(|f| !f.deltas.is_empty()) {
        deltas = deltas.saturating_add(f.deltas.len());
        out.extend(usize::try_from(f.desc).ok());
        if f.partner > 0 {
            out.extend(usize::try_from(f.partner).ok());
        }
    }
    (out, deltas)
}

/// Adds the targets to every primitive of `mesh`, and its default
/// weights and target names. Each primitive copies the whole target
/// list into the JSON, so the copies are charged to `room` (accessor
/// references left); `false`, and nothing added, once it runs out.
pub fn attach(mesh: &mut Value, morph: &Morph, room: &mut usize) -> bool {
    let prims = mesh["primitives"].as_array().map_or(0, Vec::len);
    let Some(left) = room.checked_sub(prims.saturating_mul(morph.names.len())) else {
        return false;
    };
    *room = left;
    if let Some(prims) = mesh["primitives"].as_array_mut() {
        for p in prims {
            p["targets"] = morph.targets.clone();
        }
    }
    mesh["weights"] = json!(vec![0.0; morph.names.len()]);
    mesh["extras"] = json!({ "targetNames": morph.names });
    true
}
