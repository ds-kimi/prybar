use super::canvas::Canvas;
use super::font;

const PLATE: [u8; 4] = [16, 16, 16, 205];
const WHITE: [u8; 4] = [255, 255, 255, 255];
/// Longer names are cut; the report has them whole.
const MAX_CHARS: usize = 28;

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

/// The view's caption in the top-left corner.
pub fn title(c: &mut Canvas, s: &str) {
    write(c, (0, 0), s, WHITE);
}

/// The room it takes, kept free of ruler numbers and labels.
pub fn title_box(c: &Canvas, s: &str) -> [i32; 4] {
    let (w, h) = size(c, s);
    [0, 0, w, h]
}
