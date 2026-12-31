use crate::cli::AnimatePreviewArgs;
use crate::output::Output;
use crate::run::scene;
use prybar_service::model;
use prybar_service::Result;

pub fn preview(a: &AnimatePreviewArgs, out: &Output) -> Result<u8> {
    crate::run::png_out(&a.out)?;
    // The strip is the default here, so its size is too.
    let mut opts = scene::options(&a.look, &a.motion)?;
    let strip = a.motion.strip.is_none() && a.motion.trail.is_empty();
    if strip {
        opts.motion.strip = Some(model::PREVIEW_CELLS);
        opts.size = a.look.size.unwrap_or(opts.motion.size());
    }
    out.progress(&format!("drawing {}", a.spec.display()));
    let done = model::preview(&a.spec, &a.like, &opts, &a.out)?;
    out.emit(&done, |d| {
        let mut s = scene::text(&d.picture);
        for w in &d.made.warnings {
            s += &format!("     warn: {w}\n");
        }
        s
    });
    Ok(0)
}
