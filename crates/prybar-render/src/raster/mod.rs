//! Software rasterizer: projects the posed vertices and fills triangles
//! into a color and depth buffer. The buffer is cut into bands of rows
//! filled on separate threads; each band runs every triangle in the
//! same order, so the pixels do not depend on the thread count.

mod coverage;
mod pixel;
mod queue;
mod triangle;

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
pub fn draw(t: &mut Target, cam: &Camera, mesh: Mesh, surfaces: &Surfaces) -> usize {
    let (jobs, late) = queue::queue(cam, mesh, surfaces, t.side);
    let mut hit = vec![false; jobs.len()];
    for band in bands(t, cam, (&jobs, late)) {
        hit.iter_mut().zip(band).for_each(|(a, b)| *a |= b);
    }
    hit.iter().filter(|&&h| h).count()
}

/// Runs every band on its own thread; per band, which jobs wrote a pixel.
fn bands(t: &mut Target, cam: &Camera, (jobs, late): (&[Job], usize)) -> Vec<Vec<bool>> {
    let side = t.side as usize;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(16));
    let rows = side.div_ceil(threads).max(MIN_BAND_ROWS);
    let (color, depth) = (
        t.color.chunks_mut(rows * side),
        t.depth.chunks_mut(rows * side),
    );
    std::thread::scope(|s| {
        let running: Vec<_> = color
            .zip(depth)
            .enumerate()
            .map(|(i, (color, depth))| {
                let band = Band {
                    y0: i * rows,
                    side,
                    color,
                    depth,
                };
                s.spawn(move || run(band, cam, jobs, late))
            })
            .collect();
        // A band only fails on a bug; its pixels are then left as they are.
        running.into_iter().filter_map(|h| h.join().ok()).collect()
    })
}

/// Fills every job into one band; which jobs wrote a pixel there.
fn run(mut band: Band, cam: &Camera, jobs: &[Job], late: usize) -> Vec<bool> {
    let each = jobs.iter().enumerate();
    each.map(|(i, &(c, s))| triangle::fill(&mut band, cam, c, (s, i >= late)))
        .collect()
}
