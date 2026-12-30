use crate::guard;
use crate::params::RenderArgs;
use prybar_service::model::{self, RenderOptions};
use prybar_service::ServiceError;

/// Largest side whose PNG is sent back in the reply; bigger ones are
/// written to `out` only so one call cannot flood the agent's context.
const INLINE_MAX: u32 = 2048;

pub struct Job {
    pub model: String,
    pub out: Option<std::path::PathBuf>,
    pub opts: RenderOptions,
}

pub fn job(a: &RenderArgs) -> prybar_service::Result<Job> {
    let model = guard::model_arg("model", &a.model)?;
    let out = a.out.as_deref().map(|o| guard::png("out", o)).transpose()?;
    let d = RenderOptions::default();
    let size = a.size.unwrap_or(d.size);
    if out.is_none() && !a.inline {
        return Err(ServiceError::Usage(
            "out: give a path, or set inline to true".into(),
        ));
    }
    if a.inline && size > INLINE_MAX {
        return Err(ServiceError::Usage(format!(
            "inline: size {size} is too big to return, use {INLINE_MAX} or less (or write to out)"
        )));
    }
    let opts = options(a, size)?;
    Ok(Job { model, out, opts })
}

fn options(a: &RenderArgs, size: u32) -> prybar_service::Result<RenderOptions> {
    let d = RenderOptions::default();
    let mut o = RenderOptions {
        with: guard::optional_absolute("with", a.with.as_deref())?,
        size,
        yaw: a.yaw.unwrap_or(d.yaw),
        pitch: a.pitch.unwrap_or(d.pitch),
        bodygroups: a.bodygroups.clone(),
        skin: a.skin.unwrap_or(0),
        lod: a.lod.unwrap_or(0),
        sequence: a.sequence.clone(),
        frame: a.frame.unwrap_or(0.0),
        no_includes: !a.with_includes,
        grid: a.grid.unwrap_or(d.grid),
        views: a.views.clone(),
        focus: a.focus.clone(),
        span: a.span,
        slice: a.slice,
        plain: a.plain,
        show: a.show.clone(),
        marks: a.marks.clone(),
        ruler: a.ruler,
        background: None,
    };
    o.background = match &a.background {
        Some(b) => model::background(b)?,
        None => o.annotated().then_some(model::BACKDROP),
    };
    Ok(o)
}
