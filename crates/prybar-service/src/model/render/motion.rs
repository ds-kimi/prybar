use super::{failure, mark, options, RenderOptions, Rendered};
use crate::texture::{GltfTextures, Sources};
use crate::{Result, ServiceError};
use prybar_render::{Film, Take};
use std::path::PathBuf;

/// A sequence over time instead of at one frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MotionOptions {
    /// This many moments at even times side by side (1 to 64).
    pub strip: Option<u32>,
    /// Seconds to start and end at; the whole sequence by default.
    pub from: Option<f32>,
    pub till: Option<f32>,
    /// Bones, attachments or marks whose path to draw. Without `views` and
    /// `strip` it means `quad`.
    pub trails: Vec<String>,
    /// Another sequence, shown above this one at the same times.
    pub compare: Option<String>,
    /// Also write an animated GIF here ([`super::render_to`]).
    pub gif: Option<PathBuf>,
}

/// Pixels of a strip whose cells can still be read.
const STRIP: u32 = 1536;

impl MotionOptions {
    pub fn any(&self) -> bool {
        *self != Self::default()
    }

    /// Side of the picture when none is asked for.
    pub fn size(&self) -> u32 {
        match self.strip {
            Some(n) if n > 1 => STRIP,
            _ => prybar_render::DEFAULT_SIZE,
        }
    }
}

/// Renders `takes` of the model `arg` as `o.motion` asks.
pub fn film(arg: &str, takes: &[Take], o: &RenderOptions, sources: &Sources) -> Result<Rendered> {
    let usage = |m: &str| Err(ServiceError::Usage(m.into()));
    let Some(first) = takes.first() else {
        return usage("strip, trail, compare and gif need a sequence to show");
    };
    let m = &o.motion;
    let over_time = m.strip.is_some() || m.gif.is_some() || !m.trails.is_empty();
    if (m.from.is_some() || m.till.is_some()) && !over_time {
        return usage("from and till go with strip, trail or gif");
    }
    let film = Film {
        cells: m.strip,
        from: m.from,
        till: m.till,
        trails: m.trails.clone(),
        gif: m.gif.is_some(),
    };
    let opts = options::parsed(first.ir, o, None)?;
    let mut tex = GltfTextures { sources };
    let done = prybar_render::film(takes, &film, &opts, &mut tex).map_err(|e| failure(arg, e))?;
    let mut report = done.render.report;
    mark::qc(first.ir, &mut report.markers);
    let png = done.render.image.png();
    Ok(Rendered {
        png: png.map_err(|e| ServiceError::invalid(arg, e))?,
        gif: done.gif,
        report,
    })
}
