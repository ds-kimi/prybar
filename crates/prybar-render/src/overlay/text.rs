use super::canvas::Canvas;
use super::font;

const PLATE: [u8; 4] = [16, 16, 16, 205];
pub const WHITE: [u8; 4] = [255, 255, 255, 255];
/// Longer names are cut; the report has them whole.
pub const MAX_CHARS: usize = 28;

/// A line of text and its color.
pub type Caption = (String, [u8; 4]);

/// Width and height with the plate's border.
pub fn size(c: &Canvas, s: &str) -> (i32, i32) {
    let n = s.chars().take(MAX_CHARS).count() as i32;
    ((6 * n + 1) * c.unit, 10 * c.unit)
}

/// Text on a dark plate, readable over any model.
pub fn write(c: &mut Canvas, (x, y): (i32, i32), s: &str, color: [u8; 4]) {
    let (size, u) = (size(c, s), c.unit);
    c.rect((x, y), size, PLATE);
    for (i, ch) in s.chars().take(MAX_CHARS).enumerate() {
        let left = x + u + i as i32 * 6 * u;
        for (col, bits) in font::columns(ch).into_iter().enumerate() {
            for row in (0..8).filter(|r| bits >> r & 1 == 1) {
                let at = (left + col as i32 * u, y + (row + 1) * u);
                c.rect(at, (u, u), color);
            }
        }
    }
}

/// The captions below each other in the left corner, at the bottom or top.
pub fn captions(c: &mut Canvas, all: &[Caption], bottom: bool) {
    for ((s, color), at) in all.iter().zip(boxes(c, all, bottom)) {
        write(c, (at[0], at[1]), s, *color);
    }
}

/// The room each takes, kept free of ruler numbers and labels.
pub fn boxes(c: &Canvas, all: &[Caption], bottom: bool) -> Vec<[i32; 4]> {
    let high = size(c, "").1 * all.len() as i32;
    let mut top = if bottom { c.side - high } else { 0 };
    let one = |(s, _): &Caption| {
        let (w, h) = size(c, s);
        top += h;
        [0, top - h, w, top]
    };
    all.iter().map(one).collect()
}
