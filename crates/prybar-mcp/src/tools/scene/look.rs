use crate::guard;
use crate::params::{LookArgs, MotionArgs};
use prybar_service::model::{self, MotionOptions, RenderOptions};
use prybar_service::Result;

pub fn options(a: &LookArgs, motion: MotionOptions) -> Result<RenderOptions> {
    let d = RenderOptions::default();
    let mut o = RenderOptions {
        with: guard::optional_absolute("with", a.with.as_deref())?,
        size: a.size.unwrap_or(motion.size()),
        yaw: a.yaw.unwrap_or(d.yaw),
        pitch: a.pitch.unwrap_or(d.pitch),
        bodygroups: a.bodygroups.clone(),
        skin: a.skin.unwrap_or(0),
        lod: a.lod.unwrap_or(0),
        no_includes: !a.with_includes,
        views: a.views.clone(),
        focus: a.focus.clone(),
        span: a.span,
        slice: a.slice,
        plain: a.plain,
        show: a.show.clone(),
        marks: a.marks.clone(),
        ruler: a.ruler,
        motion,
        ..d
    };
    o.background = match &a.background {
        Some(b) => model::background(b)?,
        None => o.annotated().then_some(model::BACKDROP),
    };
    Ok(o)
}

pub fn motion(m: &MotionArgs) -> Result<MotionOptions> {
    let gif = m.gif.as_deref().map(|g| guard::picture("gif", g, "gif"));
    Ok(MotionOptions {
        strip: m.strip,
        from: m.from,
        till: m.till,
        trails: m.trails.clone(),
        compare: m.compare.clone(),
        gif: gif.transpose()?,
    })
}
