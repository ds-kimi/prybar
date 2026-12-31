use glam::Vec3;

use super::{Tick, Trail};
use crate::film::event::milli;
use crate::marker::tidy;

const STEPS: [f32; 10] = [0.02, 0.05, 0.1, 0.2, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0];
/// More would run into each other.
const MOST: f32 = 12.0;

/// The trail through `points`, one a frame from frame `first` on.
pub fn trail((name, sequence): (&str, &str), points: Vec<Vec3>, (first, fps): (f32, f32)) -> Trail {
    let length = points.windows(2).map(|p| p[0].distance(p[1])).sum();
    let mut t = Trail {
        name: name.to_owned(),
        sequence: sequence.to_owned(),
        length: milli(length),
        ticks: Vec::new(),
        fastest: None,
        points,
        start: first / fps,
        fps,
    };
    let seconds = (t.points.len().saturating_sub(1)) as f32 / fps;
    let step = STEPS.iter().find(|s| seconds / **s <= MOST);
    let step = step.copied().unwrap_or(seconds / MOST);
    let from = (t.start / step - 0.01).ceil();
    let count = ((t.start + seconds) / step + 0.01).floor() - from;
    let at = (0..=count as i32).map(|i| (from + i as f32) * step);
    // A clip between two even times still has a start.
    let at = at
        .filter(|_| count >= 0.0)
        .chain((count < 0.0).then_some(t.start));
    t.ticks = at.filter_map(|at| tick(&t, at, 1.0)).collect();
    let apart = |i: &usize| t.points[*i].distance(t.points[i + 1]);
    let far = (0..t.points.len().saturating_sub(1)).max_by(|a, b| apart(a).total_cmp(&apart(b)));
    t.fastest = far.and_then(|i| tick(&t, t.start + (i as f32 + 0.5) / fps, 0.5));
    t
}

/// Place and speed at `at`, over `reach` frames to both sides of it.
fn tick(t: &Trail, at: f32, reach: f32) -> Option<Tick> {
    let end = t.start + (t.points.len().saturating_sub(1)) as f32 / t.fps;
    let (a, b) = (
        (at - reach / t.fps).max(t.start),
        (at + reach / t.fps).min(end),
    );
    let way = t.at(a)?.distance(t.at(b)?);
    Some(Tick {
        t: milli(at),
        position: tidy(t.at(at)?),
        speed: if b > a { milli(way / (b - a)) } else { 0.0 },
    })
}
