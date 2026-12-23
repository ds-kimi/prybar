//! Puts it together: armature, one node per body group choice (and LOD),
//! and the top-level glTF JSON.

mod attach;
mod choice;
mod collision;
mod labels;
mod record;
mod shared;
mod state;

use prybar_mdl::ir::ModelIr;
use serde_json::{json, Map, Value};

use crate::convention::ROOT_ROTATION;
use crate::material::{self, Textures};
use crate::{skeleton, Document, Options, Units};
pub use labels::{attachment_labels, labels, switches};
pub(crate) use state::{Room, State};

/// Writes `ir` as glTF with materials and textures from `textures`.
/// Never fails: broken values are cleaned or skipped, a model without
/// meshes still gives its skeleton, missing textures become a checker,
/// and past [`crate::buffer::MAX_BIN`] the remaining choices are left out;
/// each with a note in [`Document::notes`].
pub fn export_with(ir: &ModelIr, opts: &Options, textures: &mut dyn Textures) -> Document {
    let mut st = State::new(textures);
    st.labels = labels::labels(ir);
    let name = stem(&ir.name);
    let root = conversion(opts.units, json!({ "name": name }));
    let skel = skeleton::build(ir, root, &mut st.nodes, &mut st.buf);
    let mut roots: Vec<usize> = skel.iter().map(|s| s.root).collect();
    for (pi, part) in ir.body_parts.iter().enumerate() {
        for mi in 0..part.models.len() {
            roots.extend(choice::nodes(ir, (pi, mi), opts, skel.as_ref(), &mut st));
        }
    }
    roots.extend(collision::node(ir, opts, skel.is_some(), &mut st));
    attach::build(ir, skel.as_ref(), &mut st);
    let root = skel.as_ref().map(|s| s.root);
    let bones = skel.as_ref().map_or(&[][..], |s| &s.bones);
    crate::anim::build(ir, opts, bones, &mut st);
    record::attach(ir, opts, root, &mut st);
    let skins: Vec<Value> = skel.into_iter().map(|s| s.skin).collect();
    let mut json = assemble(&name, roots, skins, &mut st);
    material::extend(&mut json, ir, &mut st.notes);
    let notes = st.notes();
    Document {
        json,
        bin: st.buf.bin,
        notes,
    }
}

/// The top-level JSON. Empty arrays are left out: glTF forbids them.
fn assemble(name: &str, roots: Vec<usize>, skins: Vec<Value>, st: &mut State<'_>) -> Value {
    let generator = concat!("prybar ", env!("CARGO_PKG_VERSION"));
    let mut scene = json!({ "name": name });
    if !roots.is_empty() {
        scene["nodes"] = json!(roots);
    }
    let mut doc = Map::new();
    doc.insert(
        "asset".into(),
        json!({ "version": "2.0", "generator": generator }),
    );
    doc.insert("scene".into(), 0.into());
    doc.insert("scenes".into(), json!([scene]));
    let lists = st.lists(skins);
    for (key, list) in lists.into_iter().filter(|(_, l)| !l.is_empty()) {
        doc.insert(key.into(), Value::Array(list));
    }
    Value::Object(doc)
}

/// Adds the Source-to-glTF transform to `node`: -90 degrees about X
/// (Z up to Y up) and the unit scale.
fn conversion(units: Units, mut node: Value) -> Value {
    node["rotation"] = json!(ROOT_ROTATION);
    if units != Units::Source {
        node["scale"] = json!(vec![units.scale(); 3]);
    }
    node
}

/// `models/props/crate.mdl` -> `crate`.
fn stem(name: &str) -> String {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let file = match file.rsplit_once('.') {
        Some((stem, ext)) if ext.eq_ignore_ascii_case("mdl") => stem,
        _ => file,
    };
    if file.is_empty() {
        "model".into()
    } else {
        file.into()
    }
}
