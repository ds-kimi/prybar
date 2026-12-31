//! An animation read back as a table: what moves when, how far, who holds
//! what, where it rests. For looking at how an existing one is made, and at
//! what a spec made of it.

mod held;
mod pace;
mod part;
mod rest;
mod split;
mod text;
mod time;
mod worth;

pub use held::Grip;
pub use pace::{Pace, Shape};
pub use part::{Beat, Part};
pub(crate) use split::off;
pub use text::text;
use time::Time;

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
    let (thin, time) = time::thin(clip, MOST);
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

pub(crate) fn round(v: f64, to: f64) -> f64 {
    (v * to).round() / to + 0.0
}
