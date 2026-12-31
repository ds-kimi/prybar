//! The film's sheet: every take and view at some moments.

mod cell;
mod draw;

use prybar_scene::mesh::Scene;

use super::clock::Clock;
use super::held::Held;
use super::{Take, Trail};
use crate::camera::{Camera, Shot};
use crate::marker::Marker;
use crate::report::View;
use crate::surface::Surfaces;
use crate::{sheet, Image, Options};

/// All that stays the same from one moment to the next.
pub struct Stage<'a> {
    pub scene: &'a Scene,
    pub surfaces: &'a Surfaces,
    pub takes: &'a [Take<'a>],
    pub clocks: &'a [Clock],
    pub opts: &'a Options,
    pub marks: &'a Held,
    pub views: Vec<(Shot, Camera)>,
    /// For each take.
    pub trails: Vec<Vec<Trail>>,
    /// Seconds shown.
    pub range: (f32, f32),
}

/// What a sheet is for.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// One moment: times along the trails, no events.
    Still,
    /// Cells side by side, with the events nearest to each.
    Strip,
    /// One picture of a GIF, with the events that just fired.
    Frame,
}

/// Moments of a film as one picture.
pub struct Sheet<'a> {
    pub image: Image,
    pub views: Vec<View>,
    /// Those of the first cell of the take asked for.
    pub markers: Vec<Marker>,
    pub note: Option<String>,
    times: &'a [f32],
    cols: u32,
    side: u32,
}

/// Columns and rows for `times` moments of `lines` takes and views: near
/// square, the lines of one moment below each other.
pub fn layout(times: usize, lines: usize) -> (u32, u32) {
    let (n, lines) = (times.max(1) as u32, lines.max(1) as u32);
    if n == 1 {
        let cols = sheet::columns(lines);
        return (cols, lines.div_ceil(cols));
    }
    let fits = |c: &u32| *c >= n.div_ceil(*c) * lines;
    let cols = (1..n).find(fits).unwrap_or(n);
    (cols, n.div_ceil(cols) * lines)
}
