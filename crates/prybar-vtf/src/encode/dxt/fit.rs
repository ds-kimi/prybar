//! Scoring candidate endpoints exactly as the decoder will see them.

use super::Block;
use crate::decode::dxt::expand565;

#[derive(Clone, Copy)]
pub struct Fit {
    pub c0: u16,
    pub c1: u16,
    pub idx: [u8; 16],
    /// Sum of squared RGB errors over the counted pixels.
    pub err: u32,
}

/// Decoded palette, with the decoder's integer rounding.
fn palette(c0: u16, c1: u16, three: bool) -> [[i32; 3]; 4] {
    let (a, b) = (expand565(c0).map(i32::from), expand565(c1).map(i32::from));
    let mix = |wa: i32, wb: i32, d: i32| [0, 1, 2].map(|i| (a[i] * wa + b[i] * wb) / d);
    match three {
        true => [a, b, mix(1, 1, 2), [0; 3]],
        false => [a, b, mix(2, 1, 3), mix(1, 2, 3)],
    }
}

/// Picks the nearest palette entry per counted pixel; others keep index
/// 3, the transparent entry in three-colour mode.
pub fn score(px: &Block, mask: u16, c0: u16, c1: u16, three: bool) -> Fit {
    let pal = palette(c0, c1, three);
    let n = if three { 3 } else { 4 };
    let mut fit = Fit {
        c0,
        c1,
        idx: [3; 16],
        err: 0,
    };
    for (i, p) in px.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1) {
        let dist = |q: &[i32; 3]| (0..3).map(|c| (i32::from(p[c]) - q[c]).pow(2)).sum::<i32>();
        let (k, e) = pal[..n]
            .iter()
            .enumerate()
            .fold((0, i32::MAX), |best, (k, q)| match dist(q) {
                e if e < best.1 => (k, e),
                _ => best,
            });
        fit.idx[i] = k as u8;
        fit.err += e as u32;
    }
    fit
}

/// Greedy search over the 565 neighbours of both endpoints: rounding to
/// 565 alone is often one step off the best pair.
pub fn nudge(px: &Block, mask: u16, mut best: Fit, three: bool) -> Fit {
    for (shift, max) in [(11u16, 31u16), (5, 63), (0, 31)] {
        for end in 0..2 {
            for up in [false, true] {
                let c = if end == 0 { best.c0 } else { best.c1 };
                let v = c >> shift & max;
                let Some(v) = (if up {
                    v.checked_add(1).filter(|&v| v <= max)
                } else {
                    v.checked_sub(1)
                }) else {
                    continue;
                };
                let moved = c & !(max << shift) | v << shift;
                let (c0, c1) = if end == 0 {
                    (moved, best.c1)
                } else {
                    (best.c0, moved)
                };
                let next = score(px, mask, c0, c1, three);
                if next.err < best.err {
                    best = next;
                }
            }
        }
    }
    best
}

/// Orders the endpoints for the wanted mode (c0 > c1 selects four
/// colours in DXT1) and packs the block.
pub fn pack(f: &Fit, three: bool) -> [u8; 8] {
    let (mut c0, mut c1, mut idx) = (f.c0, f.c1, f.idx);
    if (three && c0 > c1) || (!three && c0 < c1) {
        (c0, c1) = (c1, c0);
        // Swapping endpoints swaps 0/1, and 2/3 in four-colour mode.
        idx.iter_mut()
            .filter(|k| !three || **k < 2)
            .for_each(|k| *k ^= 1);
    }
    if !three && c0 == c1 {
        // Equal endpoints read as three-colour mode: index 3 would be
        // transparent, and every entry is the same colour anyway.
        idx = [0; 16];
    }
    let bits = idx.iter().rev().fold(0u32, |b, &k| b << 2 | u32::from(k));
    let mut out = [0u8; 8];
    out[..2].copy_from_slice(&c0.to_le_bytes());
    out[2..4].copy_from_slice(&c1.to_le_bytes());
    out[4..].copy_from_slice(&bits.to_le_bytes());
    out
}
