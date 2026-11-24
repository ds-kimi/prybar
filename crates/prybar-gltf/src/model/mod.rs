//! Puts it together: armature, one node per body group choice (and LOD),
//! and the top-level glTF JSON.

mod choice;

use prybar_mdl::ir::ModelIr;
use serde_json::{json, Map, Value};

use crate::buffer::Builder;
use crate::material::Materials;
use crate::{skeleton, Document, Options, Units};

/// Everything gathered while walking the model.
#[derive(Debug, Default)]
struct State {
    buf: Builder,
    nodes: Vec<Value>,
    meshes: Vec<Value>,
    mats: Materials,
    notes: Vec<String>,
    /// Vertex accessors of the choice being written, shared by its LODs.
    attrs: Option<Value>,
    /// Set once the size cap was hit, so it is noted only once.
    skipped: bool,
}

/// Writes `ir` as glTF. Never fails: broken values are cleaned or
/// skipped, a model without meshes still gives its skeleton, and past
/// [`crate::buffer::MAX_BIN`] the remaining choices are left out with a
/// note in [`Document::notes`].
pub fn export(ir: &ModelIr, opts: &Options) -> Document {
    let mut st = State::default();
    let name = stem(&ir.name);
    let root = conversion(opts.units, json!({ "name": name }));
    let skel = skeleton::build(ir, root, &mut st.nodes, &mut st.buf);
    let mut roots: Vec<usize> = skel.iter().map(|s| s.root).collect();
    for (pi, part) in ir.body_parts.iter().enumerate() {
        for mi in 0..part.models.len() {
            roots.extend(choice::nodes(ir, (pi, mi), opts, skel.as_ref(), &mut st));
        }
    }
    let skins: Vec<Value> = skel.into_iter().map(|s| s.skin).collect();
    let json = assemble(&name, roots, skins, &mut st);
    Document {
        json,
        bin: st.buf.bin,
        notes: st.notes,
    }
}

/// The top-level JSON. Empty arrays are left out: glTF forbids them.
fn assemble(name: &str, roots: Vec<usize>, skins: Vec<Value>, st: &mut State) -> Value {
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
    let lists = [
        ("nodes", std::mem::take(&mut st.nodes)),
        ("meshes", std::mem::take(&mut st.meshes)),
        ("materials", std::mem::take(&mut st.mats.list)),
        ("skins", skins),
        ("accessors", std::mem::take(&mut st.buf.accessors)),
        ("bufferViews", std::mem::take(&mut st.buf.views)),
    ];
    for (key, list) in lists.into_iter().filter(|(_, l)| !l.is_empty()) {
        doc.insert(key.into(), Value::Array(list));
    }
    let len = st.buf.bin.len();
    if len > 0 {
        doc.insert("buffers".into(), json!([{ "byteLength": len }]));
    }
    Value::Object(doc)
}

/// Adds the Source-to-glTF transform to `node`: -90 degrees about X
/// (Z up to Y up) and the unit scale.
fn conversion(units: Units, mut node: Value) -> Value {
    let h = std::f32::consts::FRAC_1_SQRT_2;
    node["rotation"] = json!([-h, 0.0, 0.0, h]);
    if units == Units::Meters {
        node["scale"] = json!([0.0254, 0.0254, 0.0254]);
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
