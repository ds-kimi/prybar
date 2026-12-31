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
//! 0 looks at the front of an HL2 character (its face looks down -Y);
//! positive yaw moves the camera toward the model's left, the same way
//! the viewport's orbit turns. `pitch` is degrees above the ground.
//!
//! A material or texture that cannot be found is drawn unlit with
//! Source's pink and black checker and listed in the [`Report`], so a
//! person or an agent can see and read what is missing. With
//! [`Options::grid`] above 1, the camera turns around the model and the
//! views are laid out as a contact sheet in one image.
//!
//! Positions can be drawn on top ([`Options::show`], [`Options::marks`],
//! [`Options::ruler`]) and are always repeated as numbers in the report.
//! [`measure()`] answers in numbers alone.
//!
//! [`film()`] shows a sequence over time: cells side by side, the path of
//! a bone, two sequences to compare, a GIF. One camera frames it all.
//!
//! Output is deterministic: the same input gives the same pixels.

mod camera;
mod film;
mod image;
mod marker;
mod measure;
mod options;
mod overlay;
mod pick;
mod pose;
mod raster;
mod report;
mod sheet;
mod surface;
mod view;

use prybar_mdl::ir::ModelIr;

pub use film::{film, Film, Filmed, Fired, Moment, Take, Tick, Trail, MAX_CELLS};
pub use image::Image;
pub use marker::{point, Focus, Kind, Mark, Marker, MAX_MARKERS};
pub use measure::{
    measure, Hit, Measure, Measured, Nearest, Offset, Opening, PointReport, Probe, ProbeReport,
    Toward,
};
pub use options::{Background, Options};
pub use overlay::{Spot, State};
pub use prybar_scene::material::{Alpha, MaterialInfo, NoTextures, Textures};
pub use prybar_scene::mesh::Pick;
pub use report::{MaterialReport, MaterialStatus, Report, View};
pub use view::{Angle, Axis};

pub const DEFAULT_SIZE: u32 = 1024;
pub const MIN_SIZE: u32 = 16;
/// Past this the color and depth buffers pass a few hundred megabytes.
pub const MAX_SIZE: u32 = 4096;
pub const MAX_GRID: u32 = 16;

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
    let posed = pose::posed(ir, &scene, (opts.sequence, opts.frame))?;
    let asked = (&opts.show[..], &opts.marks[..], opts.focus.as_ref());
    let (markers, focus, cut) = marker::resolve(ir, &posed.world, asked)?;
    let mut surfaces = surface::load(ir, &scene, textures);
    if opts.plain {
        surfaces.plain();
    }
    let mesh = raster::Mesh {
        scene: &scene,
        vertices: &posed.vertices,
    };
    let (image, views) = sheet::draw(mesh, &surfaces, opts, (&markers, focus))?;
    let mut report = Report::new(ir, (&scene, &posed.vertices), opts, surfaces);
    let many = (markers.len() > sheet::SPOTS_UP_TO).then(|| crowd(markers.len()));
    let notes = lod_notes.into_iter().chain(posed.note).chain(cut);
    report.notes.extend(notes.chain(many));
    (report.frame, report.views, report.markers) = (posed.frame, views, markers);
    (report.width, report.height) = (image.width, image.height);
    Ok(Render { image, report })
}

fn crowd(n: usize) -> String {
    format!("{n} markers: their place in each view is left out; ask for fewer kinds to get it")
}
