//! DXT5 alpha block: eight-value mode between the block's extremes.

use super::Block;

pub fn encode(px: &Block) -> [u8; 8] {
    let (lo, hi) = px
        .iter()
        .fold((255u8, 0u8), |(lo, hi), p| (lo.min(p[3]), hi.max(p[3])));
    let mut out = [hi, lo, 0, 0, 0, 0, 0, 0];
    if hi == lo {
        return out;
    }
    // Same integer formula as the decoder, so the nearest pick is exact.
    let (a0, a1) = (u16::from(hi), u16::from(lo));
    let pal: [u16; 8] = std::array::from_fn(|i| match i as u16 {
        0 => a0,
        1 => a1,
        i => ((8 - i) * a0 + (i - 1) * a1) / 7,
    });
    let bits = px.iter().enumerate().fold(0u64, |bits, (p, c)| {
        let a = u16::from(c[3]);
        let k = (0..8).min_by_key(|&k| pal[k].abs_diff(a)).unwrap_or(0);
        bits | (k as u64) << (p * 3)
    });
    out[2..].copy_from_slice(&bits.to_le_bytes()[..6]);
    out
}
