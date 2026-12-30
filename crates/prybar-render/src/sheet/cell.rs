use prybar_scene::mesh::Bounds;

use crate::camera::{self, Camera, Shot};
use crate::marker::{tidy, Marker};
use crate::overlay::{self, Overlay, Spot};
use crate::raster::{self, Mesh, Target};
use crate::report::View;
use crate::surface::Surfaces;
use crate::{Image, Options};

/// Cells drawn at twice their size and averaged down smooth edges;
/// past this the buffers would grow too large, so they are drawn once.
const SUPERSAMPLE_UP_TO: u32 = 2048;
/// More markers than this in every view would flood the report.
pub const SPOTS_UP_TO: usize = 64;

/// One view of `cell` pixels, with everything asked for on top; its
/// place in the sheet is left to the caller.
pub fn one(
    mesh: Mesh,
    surfaces: &Surfaces,
    (shot, o): (&Shot, &Options),
    (cell, markers): (u32, &[Marker]),
) -> Result<(Image, View), String> {
    let cam = camera::fit(mesh.vertices, shot)
        .ok_or("The model has no vertex with a usable position to draw")?;
    let ss = if cell <= SUPERSAMPLE_UP_TO { 2 } else { 1 };
    let mut t = Target::new(cell * ss, o.background);
    let drawn = raster::draw(&mut t, &cam, mesh, surfaces)?;
    let mut img = Image::downsample(&t.color, cell * ss, ss);
    let mut spots = overlay::draw(
        &mut img,
        &Overlay {
            cam: &cam,
            depth: &t,
            markers,
            ruler: o.ruler,
            title: (!o.views.is_empty()).then(|| shot.angle.name()),
            slack: Bounds::of(mesh.vertices).radius() * 0.005,
        },
    );
    if spots.len() > SPOTS_UP_TO {
        spots.clear();
    }
    Ok((img, view(&cam, (shot, o), (cell, drawn), spots)))
}

fn view(
    cam: &Camera,
    (shot, o): (&Shot, &Options),
    (size, drawn): (u32, usize),
    spots: Vec<Spot>,
) -> View {
    let [across, up] = cam.edges().map_or([None; 2], |e| e.map(Some));
    View {
        yaw: shot.yaw,
        pitch: shot.pitch,
        x: 0,
        y: 0,
        size,
        drawn,
        name: (!o.views.is_empty()).then(|| shot.angle.name()),
        span: cam.span,
        center: tidy(cam.center),
        across,
        up,
        spots,
    }
}
