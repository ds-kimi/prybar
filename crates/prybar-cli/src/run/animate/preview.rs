use crate::cli::AnimatePreviewArgs;
use crate::output::Output;
use crate::run::scene;
use prybar_service::model;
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
    let done = model::preview(&a.spec.clone().into(), like, &opts, &a.out)?;
    out.emit(&done, |d| {
        let mut s = scene::text(&d.picture);
        for w in &d.made.warnings {
            s += &format!("     warn: {w}\n");
        }
        s += &d
            .bones
            .as_ref()
            .map(super::bones::added)
            .unwrap_or_default();
        for n in &d.notes {
            s += &format!("     note: {n}\n");
        }
        s += &super::look::findings(&d.made.checks);
        s
    });
    Ok(0)
}
