use glam::Vec3;
use prybar_scene::mesh::{Bounds, Scene, STRIDE};

use super::clock::Clock;
use super::held::Held;
use super::{trail, Take, Trail};
use crate::camera::{extent, Camera, Shot};
use crate::marker::Focus;
use crate::{pose, sheet, Options};

/// Each view and its camera.
pub type Views = Vec<(Shot, Camera)>;

/// The camera of every view, framing the model in all its poses and the
/// trails, which can run outside it.
pub fn aimed(shots: Vec<Shot>, outer: &[f32], trails: &[Vec<Trail>]) -> Result<Views, String> {
    let mut all = outer.to_vec();
    for p in trails.iter().flatten().flat_map(|t| &t.points) {
        all.extend([p.x, p.y, p.z, 0.0, 0.0, 0.0, 0.0, 0.0]);
    }
    let one = |mut s: Shot| {
        if s.focus.is_none() {
            s.middle = middle(&all, s);
        }
        Ok((s, sheet::aim(&all, &s)?))
    };
    shots.into_iter().map(one).collect()
}

/// The middle of what the view shows. Cells are small, and seen at an angle
/// the middle of the box leaves one side empty.
fn middle(vertices: &[f32], mut s: Shot) -> Option<Vec3> {
    let [_, right, up] = s.axes();
    // The nearer side looks larger, so moving the camera moves the middle.
    for _ in 0..4 {
        let cam = sheet::aim(vertices, &s).ok()?;
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for v in vertices.as_chunks::<STRIDE>().0 {
            if let Some(p) = cam.project(Vec3::from_slice(&v[..3]), 1.0) {
                (lo, hi) = (lo.min(p), hi.max(p));
            }
        }
        let off = (lo + hi) * 0.5 - 0.5;
        s.middle = Some(cam.center + (right * off.x - up * off.y) * cam.span);
    }
    s.middle.filter(|m| m.is_finite())
}

/// The shots, and the outermost vertices of the takes at `times`. A named
/// focus is the middle of where it goes.
pub fn outer(
    (takes, clocks): (&[Take], &[Clock]),
    (scene, marks): (&Scene, &Held),
    o: &Options,
    times: &[f32],
) -> Result<(Vec<Shot>, Vec<f32>), String> {
    let path = path((takes, clocks), marks, (o.focus.as_ref(), times))?;
    let all = takes.iter().zip(clocks);
    let focus = match &o.focus {
        Some(Focus::Point(p)) => Some(Vec3::from(*p)),
        Some(_) => Some(Vec3::from(Bounds::of(&path).center())),
        None => None,
    };
    let shots: Vec<Shot> = (0..sheet::cells(o))
        .map(|i| sheet::shot(o, i, focus))
        .collect();
    let mut out = Vec::new();
    for (take, clock) in all {
        for t in times {
            let at = (Some(take.sequence), clock.frame(*t));
            extent(&pose::posed(take.ir, scene, at)?.vertices, &shots, &mut out);
        }
    }
    Ok((shots, out))
}

/// Where `focus` goes in every take, laid out as vertices.
fn path(
    (takes, clocks): (&[Take], &[Clock]),
    marks: &Held,
    (focus, times): (Option<&Focus>, &[f32]),
) -> Result<Vec<f32>, String> {
    let mut path = Vec::new();
    let Some(focus) = focus else {
        return Ok(path);
    };
    for (take, clock) in takes.iter().zip(clocks) {
        for t in times {
            let p = trail::place(take, clock.frame(*t), (marks, focus))?;
            path.extend([p.x, p.y, p.z, 0.0, 0.0, 0.0, 0.0, 0.0]);
        }
    }
    Ok(path)
}
