use prybar_mdl::ir::ModelIr;
use serde_json::{json, Map, Value};

use crate::convention::{variant_name, MAX_VARIANTS, VARIANTS};

/// One variant per skin family, when there is more than one.
pub fn root(ir: &ModelIr) -> Option<Value> {
    if ir.skins.len() < 2 {
        return None;
    }
    let variants: Vec<Value> = (0..ir.skins.len().min(MAX_VARIANTS))
        .map(|f| json!({ "name": variant_name(f) }))
        .collect();
    Some(json!({ "variants": variants }))
}

/// Declares `KHR_materials_variants` on the document when the model has
/// more than one skin family. It is optional: viewers without it show
/// the first family, which is the primitives' default material.
pub fn extend(doc: &mut Value, ir: &ModelIr, notes: &mut Vec<String>) {
    let (Some(ext), Value::Object(doc)) = (root(ir), doc) else {
        return;
    };
    if ir.skins.len() > MAX_VARIANTS {
        notes.push(format!(
            "Only the first {MAX_VARIANTS} of {} skin families became material variants",
            ir.skins.len()
        ));
    }
    let mut exts = Map::new();
    exts.insert(VARIANTS.into(), ext);
    doc.insert("extensions".into(), Value::Object(exts));
    doc.insert("extensionsUsed".into(), json!([VARIANTS]));
}
