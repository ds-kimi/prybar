use super::picture::{drawn, saved};
use super::prep::Work;
use prybar_service::model;
use prybar_service::{Result, ServiceError};
use serde::Serialize;
use serde_json::{json, Value};

/// Draws first: a mistake in how to draw leaves no project behind. A model
/// with nothing to draw is no mistake, the rest is still told.
pub fn run(w: &Work) -> Result<(Value, Option<Vec<u8>>)> {
    let mut told = json!({});
    let mut png = None;
    if let Some((o, file)) = &w.picture {
        let r = drawn(w, o, &mut told)?;
        told["picture"] = match &r {
            Ok(r) => saved(r, o, file.as_ref())?,
            Err(e) => json!({ "error": e.to_string() }),
        };
        png = r.ok().map(|r| r.png);
    }
    if w.beats && !w.specs.is_empty() {
        told["beats"] = value(&model::beats(
            (&w.opts.like, w.opts.bones.as_ref()),
            None,
            &w.specs,
        )?)?;
    }
    if w.opts.out.is_some() {
        merge(&mut told, &model::animate(&w.specs, &w.opts, &|_| {})?)?;
    }
    Ok((told, png))
}

pub fn merge(told: &mut Value, made: &model::Animated) -> Result<()> {
    for (key, part) in value(made)?.as_object().into_iter().flatten() {
        // Those of a second model are only known where it was drawn.
        let old = told.get_mut(key).and_then(Value::as_array_mut);
        match (key == "problems", old, part.as_array()) {
            (true, Some(old), Some(new)) => {
                let new: Vec<_> = new.iter().filter(|p| !old.contains(p)).cloned().collect();
                old.extend(new);
            }
            _ => told[key] = part.clone(),
        }
    }
    Ok(())
}

pub fn value<T: Serialize>(v: &T) -> Result<Value> {
    let broken = |e| ServiceError::Tool(format!("encoding the result: {e}"));
    serde_json::to_value(v).map_err(broken)
}
