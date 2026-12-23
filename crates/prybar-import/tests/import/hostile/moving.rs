//! Exports of a model with everything, with a few values made wrong.

use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::{select, Index};
use prybar_import::{import, Import, NoFiles, Options};
use prybar_testkit::models::living;
use serde_json::{json, Value};
use std::sync::{Arc, LazyLock};

use crate::moving::whole;
use crate::support::File;

static WHOLE: LazyLock<File> = LazyLock::new(|| whole(&living()));

/// Where every plain value of `json` is.
fn leaves(json: &Value, at: String, out: &mut Vec<String>) {
    match json {
        Value::Array(all) => {
            for (i, v) in all.iter().enumerate() {
                leaves(v, format!("{at}/{i}"), out);
            }
        }
        Value::Object(all) => {
            for (k, v) in all {
                leaves(v, format!("{at}/{k}"), out);
            }
        }
        _ => out.push(at),
    }
}

/// What the writers index without asking.
fn holds(back: &Import) -> bool {
    let ir = &back.ir;
    let bones = ir.bones.len();
    let hung = ir.attachments.iter().all(|a| (a.bone as usize) < bones);
    let mut frames = ir.animations.iter().flat_map(|a| &a.frames);
    let mut anims = ir.sequences.iter().flat_map(|s| &s.anims);
    let meshes = ir.body_parts.iter().flat_map(|p| &p.models);
    let mut meshes = meshes.flat_map(|m| &m.meshes);
    hung && frames.all(|f| f.len() == bones)
        && anims.all(|&a| (a as usize) < ir.animations.len())
        && meshes.all(|m| {
            let mut deltas = m.flexes.iter().flat_map(|f| &f.deltas);
            deltas.all(|d| i32::from(d.index) < m.vertex_count)
        })
}

proptest! {
    #[test]
    fn wrong_values_never_panic(
        edits in vec((any::<Index>(), select(vec![
            json!(0), json!(1), json!(2), json!(7), json!(-1), json!(1e30), json!(null),
            json!("STEP"), json!("CUBICSPLINE"), json!("weights"), json!("collision"),
        ])), 0..4),
        bytes in vec((any::<Index>(), any::<u8>()), 0..4),
        like in any::<bool>(),
    ) {
        let (mut json, mut bin) = (WHOLE.json.clone(), WHOLE.bin.clone());
        let mut all = Vec::new();
        leaves(&json, String::new(), &mut all);
        for (at, value) in edits {
            *json.pointer_mut(&all[at.index(all.len())]).unwrap() = value;
        }
        for (at, byte) in bytes {
            let at = at.index(bin.len());
            bin[at] = byte;
        }
        let like = like.then(|| Arc::new(living()));
        let opts = Options { like, ..Options::default() };
        if let Ok(back) = import(&File { json, bin }.glb(), &mut NoFiles, &opts) {
            prop_assert!(holds(&back));
            let split = prybar_export::qc::QcOptions { split: false };
            prybar_export::qc::decompile_files(&back.ir, split);
        }
    }
}
