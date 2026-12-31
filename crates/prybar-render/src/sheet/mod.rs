//! The picture as a sheet of square views.

mod cell;
mod layout;

pub use cell::{aim, one, SPOTS_UP_TO};
pub use layout::{cells, columns, shot};

use glam::Vec3;

use crate::marker::Marker;
use crate::overlay::{heading, On, WHITE};
use crate::raster::Mesh;
use crate::report::View;
use crate::surface::Surfaces;
use crate::{Image, Options, MIN_SIZE};

/// The markers to draw and the point to aim at.
pub type Points<'a> = (&'a [Marker], Option<Vec3>);

/// Every view of the sheet, laid out left to right and top to bottom,
/// near square: the named views, or the camera turning around the model.
pub fn draw(
    mesh: Mesh,
    surfaces: &Surfaces,
    o: &Options,
    points: Points,
) -> Result<(Image, Vec<View>), String> {
    let count = cells(o);
    let cols = columns(count);
    let cell = (o.size / cols).max(MIN_SIZE);
    let mut sheet = Image::filled(cols * cell, count.div_ceil(cols) * cell, o.background);
    let mut views = Vec::new();
    for i in 0..count {
        let shot = shot(o, i, points.1);
        let cam = aim(mesh.vertices, &shot)?;
        let named = (!o.views.is_empty()).then(|| (heading(&cam, shot.angle.name()), WHITE));
        let on = On {
            markers: points.0,
            captions: named.as_slice(),
            ..On::default()
        };
        let (img, mut view) = one(mesh, surfaces, (&cam, &shot, o), (cell, on))?;
        let (x, y) = ((i % cols) * cell, (i / cols) * cell);
        sheet.blit(&img, x, y);
        view.place(x, y);
        views.push(view);
    }
    Ok((sheet, views))
}
