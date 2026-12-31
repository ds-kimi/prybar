//! A sequence over time: cells side by side, the paths of bones, two
//! sequences to compare, a GIF. One camera frames all of it, so what moves
//! in the picture moves in the model.

mod captions;
mod clock;
mod event;
mod framing;
mod gif;
mod held;
mod plan;
mod shoot;
mod stage;
mod times;
mod trail;

pub use event::{Fired, Moment};
pub use shoot::film;
pub use trail::{Tick, Trail};

use prybar_mdl::ir::ModelIr;

use crate::Render;

/// More would be too small to read.
pub const MAX_CELLS: u32 = 64;

/// One sequence to show. The last take is the one asked for, whose meshes are
/// drawn; those before it are there to compare.
#[derive(Debug, Clone, Copy)]
pub struct Take<'a> {
    pub ir: &'a ModelIr,
    pub sequence: usize,
    /// What the picture and the report call it.
    pub name: &'a str,
}

/// What to show of the takes. The camera, markers and the like come from
/// [`crate::Options`]; its sequence is not used, its frame only without
/// `cells`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Film {
    /// Moments at even times (1 to [`MAX_CELLS`]), for every take and view.
    /// `None` shows the one frame of the options.
    pub cells: Option<u32>,
    /// Seconds; the whole of the longest take by default.
    pub from: Option<f32>,
    pub till: Option<f32>,
    /// Marks, attachments or bones whose paths to draw.
    pub trails: Vec<String>,
    /// Also as an animated GIF.
    pub gif: bool,
}

/// The sheet, and the GIF file when asked for.
#[derive(Debug, Clone)]
pub struct Filmed {
    pub render: Render,
    pub gif: Option<Vec<u8>>,
}
