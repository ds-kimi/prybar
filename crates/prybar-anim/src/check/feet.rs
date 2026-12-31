use super::{found, Check, Finding};
use crate::rig::Role;
use crate::{Clip, Known};
use glam::DVec3;

/// Units above its lowest place at which a foot still stands.
const STANDS: f64 = 0.6;
/// Units it may slide while it stands once.
const SLIDE: f64 = 4.0;
/// Units below the lowest place in the model's own sequences.
const BELOW: f64 = 1.5;

/// A walk on the spot moves its feet back at one speed: that speed is the
/// ground's, and only what differs from it is a slide.
pub fn slide(k: &Known, clip: &Clip, _: Option<usize>) -> Vec<Finding> {
    let feet: Vec<(usize, Vec<DVec3>)> = (k.with_role(Role::Foot).into_iter())
        .map(|i| (i, clip.seen(i, None).iter().map(|r| r.pos).collect()))
        .collect();
    let stands = |p: &[DVec3]| -> Vec<bool> {
        let low = p.iter().map(|p| p.z).fold(f64::MAX, f64::min);
        p.windows(2)
            .map(|w| w[0].z.max(w[1].z) < low + STANDS)
            .collect()
    };
    let steps = |(p, on): (&[DVec3], &[bool])| -> Vec<DVec3> {
        let all = p.windows(2).zip(on).filter(|s| *s.1);
        all.map(|(w, _)| (w[1] - w[0]).with_z(0.0)).collect()
    };
    let on: Vec<Vec<bool>> = feet.iter().map(|f| stands(&f.1)).collect();
    let all: Vec<DVec3> = feet
        .iter()
        .zip(&on)
        .flat_map(|(f, on)| steps((&f.1, on)))
        .collect();
    let ground = DVec3::new(middle(&all, |s| s.x), middle(&all, |s| s.y), 0.0);
    let mut out = Vec::new();
    for ((i, p), on) in feet.iter().zip(&on) {
        let mut slid = DVec3::ZERO;
        for (f, on) in on.iter().enumerate() {
            let before = slid.length();
            slid = if *on {
                slid + (p[f + 1] - p[f]).with_z(0.0) - ground
            } else {
                DVec3::ZERO
            };
            if before <= SLIDE && slid.length() > SLIDE {
                let hint = "slides over the ground while it stands: hold it in place, or lift it for the step";
                out.push(found(
                    (k, clip),
                    Check::FootSlide,
                    (*i, f + 1),
                    (slid.length(), "units"),
                    hint,
                ));
            }
        }
    }
    out
}

fn middle(all: &[DVec3], of: fn(&DVec3) -> f64) -> f64 {
    let mut v: Vec<f64> = all.iter().map(of).collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

pub fn floor(k: &Known, clip: &Clip, own: Option<usize>) -> Vec<Finding> {
    let roles = [Role::Foot, Role::Toe, Role::Hand, Role::Calf];
    // Without feet nothing says where the ground is.
    let bones = roles
        .into_iter()
        .filter(|_| !k.with_role(Role::Foot).is_empty());
    let one = |i: usize| {
        let seen = k.own((i, None), own);
        let low = seen.iter().map(|r| r.pos.z).fold(0.0, f64::min);
        let z = clip.world.iter().map(|f| f[i].pos.z).enumerate();
        let (f, z) = z.min_by(|a, b| a.1.total_cmp(&b.1))?;
        let hint = "goes below the ground (z 0), lower than in any sequence of the model";
        (z < low - BELOW).then(|| found((k, clip), Check::Floor, (i, f), (-z, "units"), hint))
    };
    bones.flat_map(|r| k.with_role(r)).filter_map(one).collect()
}
