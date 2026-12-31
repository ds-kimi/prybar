use super::{found, Check, Finding};
use crate::rig::Role;
use crate::{Clip, Known};
use glam::DVec3;

/// Units above its lowest place at which a foot still stands.
const STANDS: f64 = 0.2;
/// Units it may slide while it stands once.
const SLIDE: f64 = 6.0;

/// The way of a foot over the ground in each step, `None` in the air.
fn steps(clip: &Clip, foot: usize) -> Vec<Option<DVec3>> {
    let path = clip.seen(foot, None);
    let low = path.iter().map(|r| r.pos.z).fold(f64::MAX, f64::min) + STANDS;
    let step = |w: &[crate::math::Rigid]| {
        let on = w[0].pos.z.max(w[1].pos.z) < low;
        on.then(|| (w[1].pos - w[0].pos).with_z(0.0))
    };
    path.windows(2).map(step).collect()
}

/// A walk on the spot moves its feet back at one speed: that speed is the
/// ground's, and only what differs from it is a slide.
pub fn slide(k: &Known, clip: &Clip, _: Option<usize>) -> Vec<Finding> {
    let feet = k.with_role(Role::Foot).into_iter();
    let feet: Vec<_> = feet.map(|i| (i, steps(clip, i))).collect();
    let all: Vec<DVec3> = feet
        .iter()
        .flat_map(|f| f.1.iter().flatten())
        .copied()
        .collect();
    // Feet that never leave the ground do not walk.
    let walks = feet.iter().any(|f| f.1.contains(&None));
    let ground = match walks {
        true => DVec3::new(middle(&all, |s| s.x), middle(&all, |s| s.y), 0.0),
        false => DVec3::ZERO,
    };
    let hint = "slides over the ground while it stands: hold it in place, or lift it for the step";
    let mut out = Vec::new();
    for (i, steps) in &feet {
        for (f, far) in stands(steps, ground) {
            if far > SLIDE {
                let at = (Check::FootSlide, (*i, f));
                out.push(found((k, clip), at.0, at.1, (far, "units"), hint));
            }
        }
    }
    out
}

/// For each time it stands: the frame where it is furthest from where it
/// came down, and how far.
fn stands(steps: &[Option<DVec3>], ground: DVec3) -> Vec<(usize, f64)> {
    let (mut out, mut slid, mut most) = (Vec::new(), DVec3::ZERO, (0, 0.0));
    for (f, step) in steps.iter().chain([&None]).enumerate() {
        if let Some(step) = step {
            slid += *step - ground;
            if slid.length() > most.1 {
                most = (f + 1, slid.length());
            }
        } else {
            out.push(most);
            (slid, most) = (DVec3::ZERO, (0, 0.0));
        }
    }
    out
}

fn middle(all: &[DVec3], of: fn(&DVec3) -> f64) -> f64 {
    let mut v: Vec<f64> = all.iter().map(of).collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}
