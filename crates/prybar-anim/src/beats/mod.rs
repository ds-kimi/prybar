//! An animation read back as a table: what moves when, how far, who holds
//! what, where it rests. For looking at how an existing one is made, and at
//! what a spec made of it.

mod held;
mod part;
mod rest;
mod split;
mod text;

pub use held::Grip;
pub use part::{Beat, Part};
pub(crate) use split::off;
pub use text::text;

use serde::Serialize;

use crate::rig::EventInfo;
use crate::{Clip, Known};

/// Frames looked at; longer clips are thinned.
const MOST: usize = 600;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Beats {
    pub sequence: String,
    pub seconds: f64,
    pub frames: usize,
    pub fps: f64,
    #[serde(rename = "loop")]
    pub looping: bool,
    /// Those that move most, each cut where its motion changes.
    pub parts: Vec<Part>,
    /// Which loose part is carried by what.
    pub held: Vec<Grip>,
    /// Nothing moves.
    pub pauses: Vec<Span>,
    /// From here on everything is all but where it ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settle: Option<Span>,
    /// Every part ends where it began.
    pub returns: bool,
    pub events: Vec<Fired>,
}

/// A part of the clip.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Span {
    pub from: f64,
    pub till: f64,
    /// The same as frames.
    pub frames: [usize; 2],
    /// And as parts of the clip, from 0 to 1.
    pub share: [f64; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fired {
    #[serde(flatten)]
    pub event: EventInfo,
    pub frame: usize,
    pub share: f64,
}

/// Reads `clip`, called `name`, with the `events` it has.
pub fn beats(k: &Known, clip: &Clip, name: &str, events: &[EventInfo]) -> Beats {
    let step = clip.world.len().div_ceil(MOST).max(1);
    let thin = Clip {
        world: clip.world.iter().step_by(step).cloned().collect(),
        fps: clip.fps / step as f64,
        looping: clip.looping,
    };
    let time = Time::new(clip, step);
    let parts = part::parts(k, &thin, &time);
    let fired = |e: &EventInfo| Fired {
        event: e.clone(),
        frame: (e.t * clip.fps).round() as usize,
        share: round(e.t / clip.seconds().max(1e-9), 100.0),
    };
    let (pauses, settle) = rest::rest(&thin, &time);
    Beats {
        sequence: name.to_owned(),
        seconds: round(clip.seconds(), 1e3),
        frames: clip.world.len(),
        fps: clip.fps,
        looping: clip.looping,
        held: held::held(k, &thin, &time),
        returns: rest::returns(&thin),
        parts,
        pauses,
        settle,
        events: events.iter().map(fired).collect(),
    }
}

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

    fn span(&self, a: usize, b: usize) -> Span {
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

pub(crate) fn round(v: f64, to: f64) -> f64 {
    (v * to).round() / to + 0.0
}
