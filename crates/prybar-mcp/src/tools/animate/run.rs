use super::prep::Work;
use prybar_service::model::{self, RenderOptions, Rendered};
use prybar_service::{Result, ServiceError};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;

/// Draws first: a mistake in how to draw leaves no project behind. A model
/// with nothing to draw is no mistake, the rest is still told.
pub fn run(w: &Work) -> Result<(Value, Option<Vec<u8>>)> {
    let mut told = json!({});
    let mut png = None;
    if let Some((o, file)) = &w.picture {
        let (r, made) = model::drawn(&w.specs, &w.opts.like, o)?;
        merge(&mut told, &made)?;
        told["picture"] = match &r {
            Ok(r) => saved(r, o, file.as_ref())?,
            Err(e) => json!({ "error": e.to_string() }),
        };
        png = r.ok().map(|r| r.png);
    }
    if w.beats {
        told["beats"] = value(&model::beats(&w.opts.like, None, &w.specs)?)?;
    }
    if w.opts.out.is_some() {
        merge(&mut told, &model::animate(&w.specs, &w.opts, &|_| {})?)?;
    }
    Ok((told, png))
}

fn merge(told: &mut Value, made: &model::Animated) -> Result<()> {
    for (key, part) in value(made)?.as_object().into_iter().flatten() {
        told[key] = part.clone();
    }
    Ok(())
}

/// Writes the picture where asked, and says what is on it.
fn saved(r: &Rendered, o: &RenderOptions, file: Option<&PathBuf>) -> Result<Value> {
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

fn value<T: Serialize>(v: &T) -> Result<Value> {
    let broken = |e| ServiceError::Tool(format!("encoding the result: {e}"));
    serde_json::to_value(v).map_err(broken)
}
