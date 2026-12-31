use serde::Serialize;

use super::clock::Clock;
use super::Take;

/// What a cell shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Moment {
    pub sequence: String,
    /// Seconds.
    pub t: f32,
    pub frame: f32,
    /// The sequence is over by then: this is its last frame.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub over: bool,
    /// The events nearer to this cell than to any other.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Fired>,
}

/// An event of the sequence.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fired {
    pub t: f32,
    /// The sound, the engine's name, or the number, with its options.
    pub event: String,
}

/// To a thousandth, for reading.
pub fn milli(v: f32) -> f32 {
    ((f64::from(v) * 1e3).round() / 1e3) as f32
}

/// Seconds an event stays written in a GIF, to be read.
const READ: f32 = 0.4;

/// The events of `take` with their times.
fn listed(take: &Take, clock: &Clock) -> Vec<Fired> {
    let events = take.ir.sequences.get(take.sequence).map(|s| &s.events);
    let one = |e: &prybar_mdl::ir::Event| {
        let what = match (e.name.is_empty(), e.event) {
            // `CL_EVENT_SOUND`: the sound says enough.
            (true, 5004) if !e.options.is_empty() => String::new(),
            (true, id) => id.to_string(),
            _ => e.name.clone(),
        };
        Fired {
            t: milli(e.cycle * clock.seconds()),
            event: format!("{what} {}", e.options).trim().to_owned(),
        }
    };
    let mut all: Vec<Fired> = events.into_iter().flatten().map(one).collect();
    all.sort_by(|a, b| a.t.total_cmp(&b.t));
    all
}

/// The events in `range` for each of `times`, those between two of them on
/// the nearest.
pub fn nearest(
    (take, clock): (&Take, &Clock),
    times: &[f32],
    range: (f32, f32),
) -> Vec<Vec<Fired>> {
    let mut out = vec![Vec::new(); times.len()];
    for e in listed(take, clock) {
        let far = |i: &usize| (times[*i] - e.t).abs();
        let near = (0..times.len()).min_by(|a, b| far(a).total_cmp(&far(b)));
        if let Some(i) = near.filter(|_| e.t >= range.0 - 0.01 && e.t <= range.1 + 0.01) {
            out[i].push(e);
        }
    }
    out
}

/// The events that fired just before `t`.
pub fn recent((take, clock): (&Take, &Clock), t: f32) -> Vec<Fired> {
    let mut all = listed(take, clock);
    all.retain(|e| e.t <= t + 0.5 / clock.fps && e.t > t - READ);
    all
}
