use glam::Vec3;

use crate::camera::Shot;
use crate::view::Angle;
use crate::Options;

/// Views the options ask for.
pub fn cells(o: &Options) -> u32 {
    match o.views.len() {
        0 => o.grid,
        n => n as u32,
    }
}

/// Columns of the sheet: the smallest square that holds every view.
pub fn columns(count: u32) -> u32 {
    let mut cols = 1;
    while cols * cols < count {
        cols += 1;
    }
    cols
}

/// The camera of view `i`.
pub fn shot(o: &Options, i: u32, focus: Option<Vec3>) -> Shot {
    let angle = o.views.get(i as usize).copied().unwrap_or(Angle::Free);
    let turn = match o.views.is_empty() {
        true => 360.0 * i as f32 / o.grid as f32,
        false => 0.0,
    };
    // Wrapped first: at a huge yaw the step would be lost to rounding.
    let free = (wrap(wrap(o.yaw) + turn), o.pitch.clamp(-89.0, 89.0));
    let (yaw, pitch) = match angle {
        Angle::Eye(_) => (180.0, 0.0),
        _ => angle.exact().map_or(free, |r| (r.1, r.2)),
    };
    Shot {
        angle,
        yaw,
        pitch,
        focus,
        middle: None,
        span: o.span,
        slice: o.slice,
    }
}

/// Degrees into (-180, 180].
fn wrap(yaw: f32) -> f32 {
    let y = yaw.rem_euclid(360.0);
    if y > 180.0 {
        y - 360.0
    } else {
        y
    }
}
