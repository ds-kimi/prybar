use super::prep::Work;
use super::run::{merge, value};
use prybar_service::model::{self, MotionOptions, RenderOptions, Rendered};
use prybar_service::Result;
use serde_json::{json, Value};
use std::path::PathBuf;

/// Draws what the last spec makes and adds to `told` what all made. New
/// bones without an animation are looked at as they stand.
pub fn drawn(w: &Work, o: &RenderOptions, told: &mut Value) -> Result<Result<Rendered>> {
    let bones = w.opts.bones.as_ref();
    if !w.specs.is_empty() {
        let (r, made) = model::drawn(&w.specs, (&w.opts.like, bones), (o, w.other.as_ref()))?;
        merge(told, &made)?;
        return Ok(r);
    }
    let still = RenderOptions {
        motion: MotionOptions::default(),
        ..o.clone()
    };
    let (parts, r) = model::parts(&w.opts.like, bones, &still)?;
    told["bones"] = value(&parts.bones)?;
    if !parts.notes.is_empty() {
        told["notes"] = json!(parts.notes);
    }
    Ok(r)
}

/// Writes the picture where asked, and says what is on it.
pub fn saved(r: &Rendered, o: &RenderOptions, file: Option<&PathBuf>) -> Result<Value> {
    let mut told = json!({ "report": value(&r.report)? });
    if let Some(file) = file {
        model::save_png(file, &r.png)?;
        told["file"] = json!(file);
    }
    if let Some((file, bytes)) = o.motion.gif.as_ref().zip(r.gif.as_ref()) {
        model::save_png(file, bytes)?;
        told["gif"] = json!(file);
    }
    Ok(told)
}
