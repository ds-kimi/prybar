use glam::Vec3;

use super::canvas::Canvas;
use super::line::line;
use super::spot::{Spot, State};
use crate::camera::Camera;
use crate::marker::{Kind, Marker};

const DARK: [u8; 4] = [16, 16, 16, 255];
const AXES: [[u8; 4]; 3] = [[235, 40, 40, 255], [30, 175, 50, 255], [50, 95, 255, 255]];
/// Share of the picture's width an axis arm takes.
const ARM: f32 = 0.07;

pub fn color(k: Kind) -> [u8; 4] {
    match k {
        Kind::Mark => [255, 70, 70, 255],
        Kind::Attachment => [255, 120, 255, 255],
        Kind::Origin => [255, 225, 40, 255],
        Kind::Bone => [70, 225, 255, 255],
        Kind::Hitbox => [110, 240, 110, 255],
        Kind::Hull => [255, 165, 50, 255],
        Kind::Eye | Kind::Illum => [255, 255, 255, 255],
    }
}

/// Axes, box edges and the line from the parent bone.
pub fn lines(c: &mut Canvas, cam: &Camera, m: &Marker) {
    let side = c.side as f32;
    let mut seg = |a: Vec3, b: Vec3, color| {
        if let (Some(a), Some(b)) = (cam.project(a, side), cam.project(b, side)) {
            line(c, [a.x, a.y], [b.x, b.y], (c.unit, color));
        }
    };
    let at = Vec3::from(m.position);
    if let Some(p) = m.parent {
        seg(p, at, color(m.kind));
    }
    for (i, a) in m.corners.iter().flat_map(|b| b.iter().enumerate()) {
        for bit in [1, 2, 4].into_iter().filter(|bit| i & bit == 0) {
            if let Some(b) = m.corners.as_ref().and_then(|b| b.get(i | bit)) {
                seg(*a, *b, color(m.kind));
            }
        }
    }
    for (axis, color) in m.axes.iter().flatten().zip(AXES) {
        seg(at, at + Vec3::from(*axis) * cam.span * ARM, color);
    }
}

/// A cross whose middle pixel is the position; hidden behind the model,
/// a hollow square around it.
pub fn point(c: &mut Canvas, k: Kind, s: &Spot) {
    let (x, y, u) = (s.x.floor() as i32, s.y.floor() as i32, c.unit);
    let arm = if k == Kind::Bone { 2 * u } else { 4 * u };
    let full = 2 * arm + 1;
    let mut bar = |dx: i32, dy: i32, size: (i32, i32), color| c.rect((x + dx, y + dy), size, color);
    match s.state {
        State::Outside => {}
        State::Visible => {
            bar(-arm - 1, -1, (full + 2, 3), DARK);
            bar(-1, -arm - 1, (3, full + 2), DARK);
            bar(-arm, 0, (full, 1), color(k));
            bar(0, -arm, (1, full), color(k));
        }
        State::Hidden => {
            // As thick as a stroke, to survive the image being scaled down.
            for (d, color) in (0..=u).map(|i| (arm - i, if i == 0 { DARK } else { color(k) })) {
                let n = 2 * d + 1;
                bar(-d, -d, (n, 1), color);
                bar(-d, d, (n, 1), color);
                bar(-d, -d, (1, n), color);
                bar(d, -d, (1, n), color);
            }
            bar(0, 0, (1, 1), color(k));
        }
    }
}
