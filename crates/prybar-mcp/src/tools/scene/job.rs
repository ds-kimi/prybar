use super::look::{motion, options};
use crate::guard;
use crate::params::RenderArgs;
use prybar_service::model::RenderOptions;
use prybar_service::{Result, ServiceError};

/// Largest side whose PNG is sent back in the reply; bigger ones are
/// written to `out` only so one call cannot flood the agent's context.
const INLINE_MAX: u32 = 2048;

pub struct Job {
    pub model: String,
    pub out: Option<std::path::PathBuf>,
    pub opts: RenderOptions,
}

pub fn job(a: &RenderArgs) -> Result<Job> {
    let usage = |why: &str| Err(ServiceError::Usage(why.into()));
    let model = guard::model_arg("model", &a.model)?;
    let out = a.out.as_deref().map(|o| guard::png("out", o)).transpose()?;
    if out.is_none() && !a.inline {
        return usage("out: give a path, or set inline to true");
    }
    if a.frame.is_some() && a.motion.strip.is_some() {
        return usage("frame: a strip shows many, use from and till");
    }
    let opts = RenderOptions {
        sequence: a.sequence.clone(),
        frame: a.frame.unwrap_or(0.0),
        grid: a.grid.unwrap_or(RenderOptions::default().grid),
        ..options(&a.look, motion(&a.motion)?)?
    };
    if a.inline {
        fits(&opts)?;
    }
    Ok(Job { model, out, opts })
}

/// Whether the picture is small enough to be sent back.
pub fn fits(o: &RenderOptions) -> Result<()> {
    match o.size > INLINE_MAX {
        true => Err(ServiceError::Usage(format!(
            "inline: size {} is too big to return, use {INLINE_MAX} or less (or write to out)",
            o.size
        ))),
        false => Ok(()),
    }
}
