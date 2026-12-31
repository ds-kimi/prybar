use glam::Vec3;

use super::canvas::Canvas;
use super::label::Labels;
use super::line::line;
use crate::camera::Camera;
use crate::film::Trail;

const COLORS: [[u8; 4]; 4] = [
    [255, 90, 40, 255],
    [40, 120, 255, 255],
    [190, 70, 230, 255],
    [20, 150, 90, 255],
];
const DARK: [u8; 4] = [16, 16, 16, 255];
const LIGHT: [u8; 4] = [255, 255, 255, 255];

pub fn color(i: usize) -> [u8; 4] {
    COLORS[i % COLORS.len()]
}

/// The path with a tick at every even time: the wider apart, the faster.
/// `now` gets a large dot.
pub fn path(c: &mut Canvas, cam: &Camera, (i, t): (usize, &Trail), now: Option<f32>) {
    let side = c.side as f32;
    let at = |p: Vec3| cam.project(p, side).map(|p| [p.x, p.y]);
    for two in t.points.windows(2) {
        if let (Some(a), Some(b)) = (at(two[0]), at(two[1])) {
            line(c, a, b, (c.unit, color(i)));
        }
    }
    let mut dot = |p: Vec3, r: i32, fill| {
        // Far outside, a pixel is no longer a number to count with.
        let near = |p: &[f32; 2]| p.iter().all(|v| (-side..2.0 * side).contains(v));
        if let Some([x, y]) = at(p).filter(near) {
            let (x, y) = (x.floor() as i32, y.floor() as i32);
            c.rect((x - r - 1, y - r - 1), (2 * r + 3, 2 * r + 3), DARK);
            c.rect((x - r, y - r), (2 * r + 1, 2 * r + 1), fill);
        }
    };
    let unit = (side as i32 / 200).max(1);
    t.ticks
        .iter()
        .for_each(|k| dot(k.position.into(), unit, LIGHT));
    if let Some(p) = now.and_then(|now| t.at(now)) {
        dot(p, 2 * unit, color(i));
    }
}

/// The time at each tick; ticks on one spot share a label.
pub fn times(c: &mut Canvas, cam: &Camera, (i, t): (usize, &Trail), labels: &mut Labels) {
    let side = c.side as f32;
    let mut groups: Vec<([f32; 2], f32, f32)> = Vec::new();
    for k in &t.ticks {
        let Some(p) = cam.project(k.position.into(), side) else {
            continue;
        };
        let near = |g: &[f32; 2]| (g[0] - p.x).hypot(g[1] - p.y) < 4.0 * c.unit as f32;
        match groups.last_mut() {
            Some(g) if near(&g.0) => g.2 = k.t,
            _ => groups.push(([p.x, p.y], k.t, k.t)),
        }
    }
    let inside = |p: &[f32; 2]| p.iter().all(|v| (0.0..side).contains(v));
    for (at, from, to) in groups.into_iter().filter(|g| inside(&g.0)) {
        let name = match from == to {
            true => format!("{from}"),
            false => format!("{from}-{to}"),
        };
        labels.put(c, (at[0], at[1]), (&name, color(i)));
    }
}
