//! S3TC block compression (DXT1, DXT5), own code from the public format
//! description. Quality first: principal-axis endpoints, least-squares
//! refinement and a 565 neighbourhood search per block.

mod alpha;
mod axis;
mod color;
mod fit;

use crate::Image;

/// One 4x4 block of RGBA pixels, row by row.
pub type Block = [[u8; 4]; 16];

#[derive(Clone, Copy)]
pub enum Kind {
    /// `punch` keeps alpha below 128 as transparent texels.
    Dxt1 {
        punch: bool,
    },
    Dxt5,
}

/// Compresses `img`; bands of block rows run on every core.
pub fn compress(img: &Image, kind: Kind) -> Vec<u8> {
    let size = match kind {
        Kind::Dxt1 { .. } => 8,
        Kind::Dxt5 => 16,
    };
    let bw = img.width.div_ceil(4) as usize;
    let bh = img.height.div_ceil(4) as usize;
    let mut out = vec![0u8; bw * bh * size];
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let per = bh.div_ceil(cores.min(bh).max(1));
    std::thread::scope(|s| {
        for (band, chunk) in out.chunks_mut(bw * size * per).enumerate() {
            s.spawn(move || {
                for (j, dst) in chunk.chunks_exact_mut(size).enumerate() {
                    let b = band * per * bw + j;
                    let px = fetch(img, b % bw * 4, b / bw * 4);
                    dst.copy_from_slice(&block(&px, kind)[..size]);
                }
            });
        }
    });
    out
}

/// Pixels past the right or bottom edge repeat the last column or row,
/// so they never pull the endpoints toward colours that are not there.
fn fetch(img: &Image, x0: usize, y0: usize) -> Block {
    let (w, h) = (img.width as usize, img.height as usize);
    std::array::from_fn(|p| {
        let x = (x0 + p % 4).min(w - 1);
        let y = (y0 + p / 4).min(h - 1);
        let at = (y * w + x) * 4;
        [
            img.rgba[at],
            img.rgba[at + 1],
            img.rgba[at + 2],
            img.rgba[at + 3],
        ]
    })
}

fn block(px: &Block, kind: Kind) -> [u8; 16] {
    let mut out = [0u8; 16];
    match kind {
        Kind::Dxt1 { punch } => {
            let mask = match punch {
                true => (0..16).fold(0u16, |m, i| m | u16::from(px[i][3] >= 128) << i),
                false => 0xffff,
            };
            let three = mask != 0xffff;
            out[..8].copy_from_slice(&color::encode(px, mask, three));
        }
        Kind::Dxt5 => {
            out[..8].copy_from_slice(&alpha::encode(px));
            out[8..].copy_from_slice(&color::encode(px, 0xffff, false));
        }
    }
    out
}
