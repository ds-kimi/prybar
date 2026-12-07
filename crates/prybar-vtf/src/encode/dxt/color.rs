//! One colour block: principal-axis endpoints, then least-squares
//! refinement while it lowers the error, then a 565 neighbour search.

use super::fit::{self, Fit};
use super::{axis, Block};

/// `mask` bit `i` is clear for pixels a punch-through block leaves
/// transparent: they neither steer the fit nor count toward the error.
/// `three` selects the DXT1 three-colour mode that has a transparent index.
pub fn encode(px: &Block, mask: u16, three: bool) -> [u8; 8] {
    if mask == 0 {
        let clear = Fit {
            c0: 0,
            c1: 0,
            idx: [3; 16],
            err: 0,
        };
        return fit::pack(&clear, true);
    }
    let (a, b) = axis::ends(px, mask);
    let mut best = fit::score(px, mask, quantize(a), quantize(b), three);
    for _ in 0..2 {
        let Some((a, b)) = refine(px, mask, &best.idx, three) else {
            break;
        };
        let next = fit::score(px, mask, quantize(a), quantize(b), three);
        if next.err >= best.err {
            break;
        }
        best = next;
    }
    fit::pack(&fit::nudge(px, mask, best, three), three)
}

/// Endpoints that best reproduce the pixels for the chosen indices, by
/// solving the 2x2 normal equations of the least-squares fit.
fn refine(px: &Block, mask: u16, idx: &[u8; 16], three: bool) -> Option<([f32; 3], [f32; 3])> {
    let w: [(f32, f32); 4] = match three {
        true => [(1.0, 0.0), (0.0, 1.0), (0.5, 0.5), (0.0, 0.0)],
        false => [
            (1.0, 0.0),
            (0.0, 1.0),
            (2.0 / 3.0, 1.0 / 3.0),
            (1.0 / 3.0, 2.0 / 3.0),
        ],
    };
    let (mut aa, mut ab, mut bb) = (0f32, 0f32, 0f32);
    let (mut ax, mut bx) = ([0f32; 3], [0f32; 3]);
    for i in (0..16).filter(|i| mask >> i & 1 == 1) {
        let (a, b) = w[usize::from(idx[i] & 3)];
        (aa, ab, bb) = (aa + a * a, ab + a * b, bb + b * b);
        for c in 0..3 {
            let x = f32::from(px[i][c]);
            (ax[c], bx[c]) = (ax[c] + a * x, bx[c] + b * x);
        }
    }
    let det = aa * bb - ab * ab;
    if det.abs() < 1e-6 {
        return None;
    }
    let e0 = [0, 1, 2].map(|c| (ax[c] * bb - bx[c] * ab) / det);
    let e1 = [0, 1, 2].map(|c| (bx[c] * aa - ax[c] * ab) / det);
    Some((e0, e1))
}

/// Nearest 565 value of an RGB colour in 0..255.
pub fn quantize(c: [f32; 3]) -> u16 {
    let q = |v: f32, max: f32| (v.clamp(0.0, 255.0) / 255.0 * max + 0.5) as u16;
    q(c[0], 31.0) << 11 | q(c[1], 63.0) << 5 | q(c[2], 31.0)
}
