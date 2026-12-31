use crate::cli::AnimateBonesArgs;
use crate::output::Output;
use crate::run::scene;
use prybar_service::model::{self, AddedBones, MotionOptions, Parts, SpecInput};
use prybar_service::Result;
use serde_json::json;
use std::fmt::Write;

pub fn bones(a: &AnimateBonesArgs, out: &Output) -> Result<u8> {
    a.out.as_deref().map_or(Ok(()), crate::run::png_out)?;
    let opts = scene::options(&a.look, MotionOptions::default())?;
    let spec = a.spec.clone().map(SpecInput::from);
    let (parts, picture) = model::parts(&a.model, spec.as_ref(), &opts)?;
    let mut told = json!(parts);
    if let Some(file) = &a.out {
        let picture = picture?;
        model::save_png(file, &picture.png)?;
        told["file"] = json!(file);
    }
    out.emit(&told, |_| text(&parts));
    Ok(0)
}

fn text(p: &Parts) -> String {
    let mut s = p.bones.as_ref().map(added).unwrap_or_default();
    for q in &p.pieces {
        let (id, n, on) = (q.id, q.triangles, q.materials.join(", "));
        let (a, b) = (q.min, q.max);
        let _ = writeln!(
            s,
            "{id:>4}  {n} triangles, {on}, {}: {a:?} to {b:?}",
            q.part
        );
    }
    if p.pieces_total > p.pieces.len() {
        let _ = writeln!(s, "      and {} smaller", p.pieces_total - p.pieces.len());
    }
    s
}

pub fn added(b: &AddedBones) -> String {
    let mut s = String::new();
    for o in &b.added {
        let (name, parent, at, n) = (&o.name, &o.parent, o.at, o.vertices);
        let _ = writeln!(s, "ok   bone {name} on {parent} at {at:?}, {n} vertices");
    }
    for w in &b.warnings {
        let _ = writeln!(s, "     warn: {w}");
    }
    s
}
