use crate::cli::AnimatePreviewArgs;
use crate::output::Output;
use crate::run::scene;
use prybar_service::model::{self, Beside, Previewed};
use prybar_service::Result;

pub fn preview(a: &AnimatePreviewArgs, out: &Output) -> Result<u8> {
    crate::run::png_out(&a.out)?;
    let mut motion = scene::motion(&a.motion)?;
    if motion.strip.is_none() && motion.trails.is_empty() {
        motion.strip = Some(model::PREVIEW_CELLS);
    }
    let opts = scene::options(&a.look, motion)?;
    out.progress(&format!("drawing {}", a.spec.display()));
    let bones = a.bones.clone().map(Into::into);
    let like = (&*a.like, bones.as_ref());
    let other = a.other.clone().map(|model| Beside {
        model,
        spec: a.other_spec.clone().map(Into::into),
    });
    let done = model::preview(
        &a.spec.clone().into(),
        like,
        (&opts, other.as_ref()),
        &a.out,
    )?;
    out.emit(&done, text);
    Ok(0)
}

/// What to look at comes before the rest: the picture rarely shows it.
fn text(d: &Previewed) -> String {
    let mut s = scene::text(&d.picture);
    for p in &d.problems {
        s += &format!("     warn: {p}\n");
    }
    s += &super::text::motion(&d.made);
    s += &d
        .bones
        .as_ref()
        .map(super::bones::added)
        .unwrap_or_default();
    for n in &d.notes {
        s += &format!("     note: {n}\n");
    }
    s
}
