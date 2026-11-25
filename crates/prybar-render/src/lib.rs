//! Headless CPU renderer for parsed Source models: no GPU, no window.
//!
//! Geometry, body groups, skins and poses come from `prybar-scene`, the
//! same code the viewport and the glTF writer use, so a render shows
//! what both of them show. Pixels are rasterized in software with a
//! z-buffer, perspective-correct bilinear texture sampling, a Lambert
//! key light plus ambient, `$alphatest` cut-outs and `$translucent`
//! blending (drawn after the rest, far to near), at 2x2 supersampling.
//! Faces are drawn from both sides, lit by the side facing the camera,
//! so open meshes do not show holes from behind.
//!
//! Camera: auto-framed so every vertex fits with a small margin. `yaw`
//! 0 looks at the front of an HL2 character (its face looks down -X);
//! positive yaw moves the camera toward the model's left, the same way
//! the viewport's orbit turns. `pitch` is degrees above the ground.
//!
//! A material or texture that cannot be found is drawn unlit with
//! Source's pink and black checker and listed in the [`Report`], so a
//! person or an agent can see and read what is missing. With
//! [`Options::grid`] above 1, the camera turns around the model and the
//! views are laid out as a contact sheet in one image.
//!
//! Output is deterministic: the same input gives the same pixels.

mod camera;
mod image;
mod pick;
mod pose;
mod raster;
mod report;
mod sheet;
mod surface;

use prybar_mdl::ir::ModelIr;

pub use image::Image;
pub use prybar_scene::material::{Alpha, MaterialInfo, NoTextures, Textures};
pub use prybar_scene::mesh::Pick;
pub use report::{MaterialReport, MaterialStatus, Report, View};

pub const DEFAULT_SIZE: u32 = 1024;
pub const MIN_SIZE: u32 = 16;
/// Past this the color and depth buffers pass a few hundred megabytes.
pub const MAX_SIZE: u32 = 4096;
pub const MAX_GRID: u32 = 16;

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
        }
    }
}

/// The picture and what went into it.
#[derive(Debug, Clone)]
pub struct Render {
    pub image: Image,
    pub report: Report,
}

/// Renders `ir` as `opts` asks, materials and textures from `textures`.
/// Fails on options out of range, a skin, LOD, body group choice or
/// sequence the model does not have, or a model with nothing to draw;
/// a missing texture is not a failure.
pub fn render(ir: &ModelIr, opts: &Options, textures: &mut dyn Textures) -> Result<Render, String> {
    report::check(opts)?;
    let lod_notes = pick::check(ir, &opts.pick)?;
    let scene = prybar_scene::mesh::build(ir, &opts.pick)?;
    let pose::Posed {
        vertices,
        note,
        frame,
    } = pose::posed(ir, &scene, opts)?;
    let surfaces = surface::load(ir, &scene, textures);
    let (image, views) = sheet::draw(
        raster::Mesh {
            scene: &scene,
            vertices: &vertices,
        },
        &surfaces,
        opts,
    )?;
    let mut report = Report::new(ir, (&scene, &vertices), opts, surfaces);
    report.notes.extend(lod_notes.into_iter().chain(note));
    report.frame = frame;
    report.views = views;
    (report.width, report.height) = (image.width, image.height);
    Ok(Render { image, report })
}
