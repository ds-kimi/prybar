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

/// The events of `take` for each of `times`, those between them on the
/// nearest.
pub fn fired(take: &Take, clock: &Clock, times: &[f32], range: (f32, f32)) -> Vec<Vec<Fired>> {
    let mut out = vec![Vec::new(); times.len()];
    let events = take.ir.sequences.get(take.sequence).map(|s| &s.events);
    for e in events.into_iter().flatten() {
        let t = e.cycle * clock.seconds();
        let far = |i: &usize| (times[*i] - t).abs();
        let near = (0..times.len()).min_by(|a, b| far(a).total_cmp(&far(b)));
        if let Some(i) = near.filter(|_| t >= range.0 - 0.01 && t <= range.1 + 0.01) {
            let t = milli(t);
            out[i].push(Fired { t, event: name(e) });
        }
    }
    out.iter_mut()
        .for_each(|e| e.sort_by(|a, b| a.t.total_cmp(&b.t)));
    out
}

fn name(e: &prybar_mdl::ir::Event) -> String {
    let what = match e.name.is_empty() {
        // `CL_EVENT_SOUND`: the sound says enough.
        true if e.event == 5004 && !e.options.is_empty() => return e.options.clone(),
        true => e.event.to_string(),
        false => e.name.clone(),
    };
    format!("{what} {}", e.options).trim_end().to_owned()
}
