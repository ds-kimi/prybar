use prybar_scene::mesh::Pick;

use crate::marker::{Focus, Kind, Mark};
use crate::view::Angle;
use crate::DEFAULT_SIZE;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Background {
    Transparent,
    /// Straight RGBA.
    Solid([u8; 4]),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// Width and height of the image in pixels. A grid splits it into
    /// square cells of `size / columns` (columns = ceil(sqrt(grid))), so
    /// the sheet can come out a few pixels narrower, and shorter when
    /// the last row is not needed.
    pub size: u32,
    /// Degrees; see the crate docs for the convention.
    pub yaw: f32,
    /// Degrees above the ground, kept within +-89.
    pub pitch: f32,
    /// Body groups, skin family and LOD.
    pub pick: Pick,
    /// Sequence index to pose the model with; bind pose when `None`.
    pub sequence: Option<usize>,
    /// Frame of the sequence, fractional, clamped to its range.
    pub frame: f32,
    pub background: Background,
    /// Number of views around the model (1 to [`MAX_GRID`]).
    pub grid: u32,
    /// Cells of the sheet, instead of `grid`: exact views along an axis
    /// (no perspective), or [`Angle::Free`] for the `yaw`/`pitch` one.
    pub views: Vec<Angle>,
    /// What the camera aims at; the middle of the model when `None`.
    pub focus: Option<Focus>,
    /// Units across the picture, measured at the focus. `None` shows the
    /// whole model, or a quarter of it around a focus.
    pub span: Option<f32>,
    /// Leave out everything more than this many units in front of the
    /// focus, to see inside.
    pub slice: Option<f32>,
    /// Light grey instead of the textures, to see the shape of dark parts.
    pub plain: bool,
    /// Positions to mark.
    pub show: Vec<Kind>,
    /// The caller's own points to mark.
    pub marks: Vec<Mark>,
    /// Numbered unit grid over the exact views.
    pub ruler: bool,
}

impl Default for Options {
    /// A three-quarter front view slightly from above, like the
    /// viewport's starting camera.
    fn default() -> Self {
        Self {
            size: DEFAULT_SIZE,
            yaw: 35.0,
            pitch: 15.0,
            pick: Pick::default(),
            sequence: None,
            frame: 0.0,
            background: Background::Transparent,
            grid: 1,
            views: Vec::new(),
            focus: None,
            span: None,
            slice: None,
            plain: false,
            show: Vec::new(),
            marks: Vec::new(),
            ruler: false,
        }
    }
}
