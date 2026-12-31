mod hidden;
mod ticks;

pub use hidden::hidden;

use glam::{Mat4, Vec3};
use prybar_scene::pose;
use serde::Serialize;

use super::clock::Clock;
use super::held::Held;
use super::{times, Take};
use crate::marker::{self, Focus};

/// The path of one bone, attachment or mark, in model space.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Trail {
    pub name: String,
    pub sequence: String,
    /// Units travelled.
    pub length: f32,
    /// Places at even times, as on the picture.
    pub ticks: Vec<Tick>,
    /// Halfway between the two frames that are farthest apart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fastest: Option<Tick>,
    /// One for each frame from `start` on.
    #[serde(skip)]
    pub(crate) points: Vec<Vec3>,
    #[serde(skip)]
    pub(crate) start: f32,
    #[serde(skip)]
    pub(crate) fps: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Tick {
    /// Seconds.
    pub t: f32,
    pub position: [f32; 3],
    /// Units a second.
    pub speed: f32,
}

impl Trail {
    /// The place at `t`, between two frames when it is.
    pub(crate) fn at(&self, t: f32) -> Option<Vec3> {
        let last = self.points.len().checked_sub(1)?;
        let f = ((t - self.start) * self.fps).clamp(0.0, last as f32);
        let i = f as usize;
        let (a, b) = (self.points[i], self.points[(i + 1).min(last)]);
        Some(a.lerp(b, f - i as f32))
    }
}

/// The trails of every take.
pub fn all(
    (takes, clocks): (&[Take], &[Clock]),
    (names, marks): (&[String], &Held),
    range: (f32, f32),
) -> Result<Vec<Vec<Trail>>, String> {
    let one = |(take, clock): (&Take, &Clock), name: &String| {
        let focus: Focus = name.parse().map_err(|e| format!("Trail: {e}"))?;
        if let Focus::Point(_) = focus {
            return Err(format!(
                "Trail `{name}`: a bare point does not move; name a bone or attachment, or mark a point on a bone (name=x,y,z@bone)"
            ));
        }
        let (first, last) = times::frames(range, clock);
        let frames = first as usize..=last as usize;
        let points = frames.map(|f| place(take, f as f32, (marks, &focus)));
        let points = points.collect::<Result<Vec<_>, _>>()?;
        Ok(ticks::trail((name, take.name), points, (first, clock.fps)))
    };
    let take = |t| names.iter().map(|n| one(t, n)).collect();
    takes.iter().zip(clocks).map(take).collect()
}

/// Where `focus` is at `frame`.
pub fn place(take: &Take, frame: f32, (marks, focus): (&Held, &Focus)) -> Result<Vec3, String> {
    let world = world(take, frame);
    let (_, at, _) = marker::resolve(take.ir, &world, (&[], &marks.at(&world), Some(focus)))?;
    Ok(at.unwrap_or_default())
}

/// The bones at `frame`, bone space to model space.
pub fn world(take: &Take, frame: f32) -> Vec<Mat4> {
    let locals = pose::sample(take.ir, take.sequence, frame).unwrap_or_default();
    pose::compose(&take.ir.bones, &locals)
}
