use crate::camera;
use crate::raster::{self, Mesh, Target};
use crate::report::View;
use crate::surface::Surfaces;
use crate::{Background, Image, Options, MIN_SIZE};

/// Cells drawn at twice their size and averaged down smooth edges;
/// past this the buffers would grow too large, so they are drawn once.
const SUPERSAMPLE_UP_TO: u32 = 2048;

/// Every view of the grid, the camera turning around the model, laid
/// out left to right and top to bottom in a near-square sheet.
pub fn draw(mesh: Mesh, surfaces: &Surfaces, o: &Options) -> Result<(Image, Vec<View>), String> {
    let cols = columns(o.grid);
    let rows = o.grid.div_ceil(cols);
    let cell = (o.size / cols).max(MIN_SIZE);
    let mut sheet = Image::filled(cols * cell, rows * cell, o.background);
    let pitch = o.pitch.clamp(-89.0, 89.0);
    let mut views = Vec::new();
    for i in 0..o.grid {
        // Wrapped first: at a huge yaw the step would be lost to rounding.
        let yaw = wrap(wrap(o.yaw) + 360.0 * i as f32 / o.grid as f32);
        let (img, drawn) = one(mesh, surfaces, (yaw, pitch), (cell, o.background))?;
        let (x, y) = ((i % cols) * cell, (i / cols) * cell);
        sheet.blit(&img, x, y);
        let size = cell;
        views.push(View {
            yaw,
            pitch,
            x,
            y,
            size,
            drawn,
        });
    }
    Ok((sheet, views))
}

fn one(
    mesh: Mesh,
    surfaces: &Surfaces,
    (yaw, pitch): (f32, f32),
    (cell, bg): (u32, Background),
) -> Result<(Image, usize), String> {
    let cam = camera::fit(mesh.vertices, yaw, pitch)
        .ok_or("The model has no vertex with a usable position to draw")?;
    let ss = if cell <= SUPERSAMPLE_UP_TO { 2 } else { 1 };
    let mut t = Target::new(cell * ss, bg);
    let drawn = raster::draw(&mut t, &cam, mesh, surfaces)?;
    Ok((Image::downsample(&t.color, cell * ss, ss), drawn))
}

/// Columns of the sheet: the smallest square that holds every view.
pub fn columns(grid: u32) -> u32 {
    let mut cols = 1;
    while cols * cols < grid {
        cols += 1;
    }
    cols
}

/// Degrees into (-180, 180].
fn wrap(yaw: f32) -> f32 {
    let y = yaw.rem_euclid(360.0);
    if y > 180.0 {
        y - 360.0
    } else {
        y
    }
}
