use prybar_scene::pose;

use super::{Film, Take};

/// The frames of a take and how fast they go.
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    pub fps: f32,
    pub last: f32,
}

impl Clock {
    pub fn of(take: &Take) -> Result<Self, String> {
        let (ir, seq) = (take.ir, take.sequence);
        let anim = pose::animation(ir, seq).filter(|_| pose::sample(ir, seq, 0.0).is_some());
        let anim = anim.ok_or_else(|| {
            let why = crate::pose::cause(ir, seq);
            format!("Sequence {} cannot be shown: {why}", take.name)
        })?;
        Ok(Self {
            fps: pose::rate(anim),
            last: (anim.frames.len().min(pose::MAX_FRAMES) - 1) as f32,
        })
    }

    pub fn seconds(&self) -> f32 {
        self.last / self.fps
    }

    /// The whole frame shown at `t`: the last one after the end.
    pub fn frame(&self, t: f32) -> f32 {
        (t * self.fps).round().clamp(0.0, self.last)
    }
}

/// The seconds to show.
pub fn range(film: &Film, clocks: &[Clock]) -> Result<(f32, f32), String> {
    let end = clocks.iter().map(Clock::seconds).fold(0.0, f32::max);
    let (from, till) = (film.from.unwrap_or(0.0), film.till.unwrap_or(end));
    // An end read off a report is rounded.
    let late = end + 0.01;
    if !(0.0..=late).contains(&from) || !(0.0..=late).contains(&till) {
        return Err(format!(
            "From and till must be 0 to {:.2} seconds, where the sequence ends",
            end
        ));
    }
    if from > till {
        return Err(format!("From ({from}) is after till ({till})"));
    }
    Ok((from.min(end), till.min(end)))
}
