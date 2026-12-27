//! Software rasterizer: projects the posed vertices and fills triangles
//! into a color and depth buffer. The buffer is cut into bands of rows
//! filled on separate threads; each band runs every triangle in the
//! same order, so the pixels do not depend on the thread count.

mod coverage;
mod pixel;
mod queue;
mod triangle;

use std::sync::Mutex;

use prybar_scene::mesh::Scene;

use crate::camera::Camera;
use crate::surface::Surfaces;
use crate::Background;

use queue::{Corner, Job};

/// The scene's parts and indices over posed vertices (scene layout).
#[derive(Debug, Clone, Copy)]
pub struct Mesh<'a> {
    pub scene: &'a Scene,
    pub vertices: &'a [f32],
}

/// A square color buffer (straight RGBA) with its depth buffer.
pub struct Target {
    pub side: u32,
    pub color: Vec<[u8; 4]>,
    depth: Vec<f32>,
}

/// Rows `y0..y0 + rows` of a target, owned by one thread.
struct Band<'a> {
    y0: usize,
    side: usize,
    color: &'a mut [[u8; 4]],
    depth: &'a mut [f32],
}

/// Per band, which jobs wrote a pixel there.
type Hits = Vec<Vec<bool>>;

/// The color and depth rows of one band.
type Rows<'a> = (&'a mut [[u8; 4]], &'a mut [f32]);

/// Fewer rows per thread would cost more in setup than they save.
const MIN_BAND_ROWS: usize = 32;

impl Target {
    pub fn new(side: u32, bg: Background) -> Self {
        let fill = match bg {
            Background::Transparent => [0; 4],
            Background::Solid(c) => c,
        };
        let n = side as usize * side as usize;
        Self {
            side,
            color: vec![fill; n],
            depth: vec![f32::INFINITY; n],
        }
    }
}

/// Draws every triangle and returns how many covered a pixel.
/// Fails, rather than return a half-drawn picture, when a helper
/// thread stopped or the triangles would take too long.
pub fn draw(
    t: &mut Target,
    cam: &Camera,
    mesh: Mesh,
    surfaces: &Surfaces,
) -> Result<usize, String> {
    let (jobs, late) = queue::queue(cam, mesh, surfaces, t.side);
    queue::check(&jobs, t.side)?;
    let mut hit = vec![false; jobs.len()];
    for band in bands(t, cam, (&jobs, late))? {
        hit.iter_mut().zip(band).for_each(|(a, b)| *a |= b);
    }
    Ok(hit.iter().filter(|&&h| h).count())
}

/// Fills every band; per band, which jobs wrote a pixel. Helper threads
/// and this one take bands from a shared queue, so a thread the system
/// refuses to start only makes the render slower.
fn bands(t: &mut Target, cam: &Camera, (jobs, late): (&[Job], usize)) -> Result<Hits, String> {
    let side = t.side as usize;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(16));
    let rows = side.div_ceil(threads).max(MIN_BAND_ROWS);
    let (color, depth) = (
        t.color.chunks_mut(rows * side),
        t.depth.chunks_mut(rows * side),
    );
    let queue = Mutex::new(color.zip(depth).enumerate());
    let work = || {
        let mut done = Vec::new();
        while let Some(item) = queue.lock().ok().and_then(|mut q| q.next()) {
            done.push(run(item, (rows, side), cam, (jobs, late)));
        }
        done
    };
    std::thread::scope(|s| {
        let helpers: Vec<_> = (1..threads)
            .filter_map(|_| std::thread::Builder::new().spawn_scoped(s, work).ok())
            .collect();
        let mut all = work();
        for h in helpers {
            all.extend(
                h.join()
                    .map_err(|_| "A drawing thread stopped; nothing was rendered")?,
            );
        }
        Ok(all)
    })
}

/// Fills every job into band `i` of `rows` rows; which jobs wrote a
/// pixel there.
fn run(
    (i, (color, depth)): (usize, Rows),
    (rows, side): (usize, usize),
    cam: &Camera,
    (jobs, late): (&[Job], usize),
) -> Vec<bool> {
    let mut band = Band {
        y0: i * rows,
        side,
        color,
        depth,
    };
    let each = jobs.iter().enumerate();
    each.map(|(i, &(c, s))| triangle::fill(&mut band, cam, c, (s, i >= late)))
        .collect()
}
