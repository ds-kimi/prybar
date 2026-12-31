use super::{round, Span};
use crate::Clip;

/// Turns looked-at frames into spans.
pub(crate) struct Time {
    fps: f64,
    last: usize,
    step: usize,
}

impl Time {
    fn new(clip: &Clip, step: usize) -> Self {
        Self {
            fps: clip.fps,
            last: clip.world.len().saturating_sub(1),
            step,
        }
    }

    /// Seconds of each step from `a` to `b`.
    pub(super) fn steps(&self, a: usize, b: usize) -> Vec<f64> {
        let at = |f: usize| (f * self.step).min(self.last) as f64 / self.fps;
        (a..b).map(|f| at(f + 1) - at(f)).collect()
    }

    pub(super) fn span(&self, a: usize, b: usize) -> Span {
        let frames = [a, b].map(|f| (f * self.step).min(self.last));
        let [from, till] = frames.map(|f| round(f as f64 / self.fps, 1e3));
        let share = frames.map(|f| round(f as f64 / self.last.max(1) as f64, 100.0));
        Span {
            from,
            till,
            frames,
            share,
        }
    }
}

/// `clip` with no more than about `most` frames, and what they are in it.
/// The end counts, also when even steps miss it.
pub(super) fn thin(clip: &Clip, most: usize) -> (Clip, Time) {
    let last = clip.world.len().saturating_sub(1);
    let step = clip.world.len().div_ceil(most).max(1);
    let end = clip.world.last().filter(|_| !last.is_multiple_of(step));
    let thin = Clip {
        world: clip
            .world
            .iter()
            .step_by(step)
            .chain(end)
            .cloned()
            .collect(),
        fps: clip.fps / step as f64,
        looping: clip.looping,
    };
    (thin, Time::new(clip, step))
}
