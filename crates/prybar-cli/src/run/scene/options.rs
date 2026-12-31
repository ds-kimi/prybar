use crate::cli::{LookArgs, MotionArgs};
use prybar_service::model::{self, MotionOptions, RenderOptions};
use prybar_service::{Result, ServiceError};

pub fn options(a: &LookArgs, m: &MotionArgs) -> Result<RenderOptions> {
    let motion = motion(m)?;
    let mut opts = RenderOptions {
        with: a.with.clone(),
        size: a.size.unwrap_or(motion.size()),
        yaw: a.yaw,
        pitch: a.pitch,
        bodygroups: a.bodygroup.clone(),
        skin: a.skin,
        lod: a.lod,
        no_includes: a.no_includes,
        views: a.view.clone(),
        focus: a.focus.clone(),
        span: a.span,
        slice: a.slice,
        plain: a.plain,
        show: a.show.clone(),
        marks: a.mark.clone(),
        ruler: a.ruler,
        motion,
        ..RenderOptions::default()
    };
    opts.background = match &a.background {
        Some(b) => model::background(b)?,
        None => opts.annotated().then_some(model::BACKDROP),
    };
    Ok(opts)
}

fn motion(m: &MotionArgs) -> Result<MotionOptions> {
    let other = |g: &&std::path::PathBuf| {
        let gif = |e: &std::ffi::OsStr| e.eq_ignore_ascii_case("gif");
        !g.extension().is_some_and(gif)
    };
    if let Some(g) = m.gif.as_ref().filter(other) {
        let why = format!("--gif: `{}` must end in .gif", g.display());
        return Err(ServiceError::Usage(why));
    }
    Ok(MotionOptions {
        strip: m.strip,
        from: m.from,
        till: m.till,
        trails: m.trail.clone(),
        compare: m.compare.clone(),
        gif: m.gif.clone(),
    })
}
