//! The numbered unit grid of an exact view.

mod ticks;

use ticks::{step, ticks};

use crate::overlay::canvas::Canvas;
use crate::overlay::label::Labels;
use crate::overlay::text;
use crate::view::Axis;

const LIGHT: [u8; 4] = [255, 255, 255, 120];
const DARK: [u8; 4] = [0, 0, 0, 120];
const FINE: [u8; 4] = [128, 128, 128, 110];
/// The lines where a coordinate is 0.
const ZERO: [u8; 4] = [255, 225, 40, 200];
const INK: [u8; 4] = [255, 255, 255, 255];

/// Distance between numbered lines, and how many parts the finer lines
/// split it into.
struct Step {
    size: f64,
    parts: i64,
    decimals: usize,
}

/// Lines at round values with their numbers along the bottom and left
/// edges. Major lines are a light and a dark one side by side, to show
/// on any model.
pub fn draw(c: &mut Canvas, [across, up]: &[Axis; 2], labels: &mut Labels) {
    let step = step(f64::from((across.to - across.from).abs()), c);
    for (axis, upright) in [(across, true), (up, false)] {
        for (n, at) in ticks(axis, &step, c.side) {
            let at = if upright { at } else { c.side - 1 - at };
            let color = match n {
                0 => ZERO,
                n if n % step.parts == 0 => LIGHT,
                _ => FINE,
            };
            rule(c, at, upright, color);
            if n % step.parts == 0 {
                rule(c, at + 1, upright, DARK);
                let value = n as f64 * step.size / step.parts as f64;
                number(
                    c,
                    (at, upright),
                    &format!("{value:.*}", step.decimals),
                    labels,
                );
            }
        }
    }
}

fn rule(c: &mut Canvas, at: i32, upright: bool, color: [u8; 4]) {
    let side = c.side;
    match upright {
        true => c.rect((at, 0), (1, side), color),
        false => c.rect((0, at), (side, 1), color),
    }
}

/// Written centered on its line, unless something is there already.
fn number(c: &mut Canvas, (at, upright): (i32, bool), s: &str, labels: &mut Labels) {
    let (w, h) = text::size(c, s);
    let (x, y) = match upright {
        true => (at - w / 2, c.side - h),
        false => (0, at - h / 2),
    };
    if labels.free((x, y), (w, h), c.side) {
        text::write(c, (x, y), s, INK);
        labels.take([x, y, x + w, y + h]);
    }
}
