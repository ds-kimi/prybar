use glam::Vec3;

use super::fit::{circle, Circle};
use super::{loops::loops, Opening};
use crate::marker::tidy;
use crate::measure::point::nearest;
use crate::measure::soup::Soup;

/// Openings returned.
const MAX_FOUND: usize = 8;
/// Rings looked at closely; each takes a pass over every triangle.
const MAX_TRIED: usize = 64;

/// Round openings facing `dir`: closest to `focus` first, or the ones
/// farthest out that way. Of the rings along one tube only its mouth is kept.
pub fn find(
    soup: &Soup,
    (dir, focus): (Vec3, Option<Vec3>),
    size: f32,
) -> (Vec<Opening>, Option<String>) {
    let mut kept = tubes(soup, dir, size);
    if let Some(f) = focus {
        kept.sort_by(|a, b| a.center.distance(f).total_cmp(&b.center.distance(f)));
    }
    let found = kept.len();
    kept.truncate(MAX_TRIED);
    let mut out: Vec<Opening> = kept.iter().map(|k| open(soup, k, dir, size)).collect();
    // Stable, so the order above stands among the open ones.
    out.sort_by_key(|o| !o.open);
    out.truncate(MAX_FOUND);
    let note = match found {
        0 => {
            Some("No round opening faces that way: look with a render and probe instead".to_owned())
        }
        n if n > MAX_FOUND => Some(format!(
            "{n} round openings found, {MAX_FOUND} listed; a focus lists the closest to it first"
        )),
        _ => None,
    };
    (out, note)
}

/// The mouth of each round tube, farthest out first.
fn tubes(soup: &Soup, dir: Vec3, size: f32) -> Vec<Circle> {
    let rings = loops(soup, dir, size);
    let mut rings: Vec<Circle> = rings.iter().filter_map(|l| circle(l, dir)).collect();
    rings.sort_by(|a, b| b.center.dot(dir).total_cmp(&a.center.dot(dir)));
    let mut kept: Vec<Circle> = Vec::new();
    for r in rings {
        if kept.len() < 4096 && !kept.iter().any(|k| within(k, &r, dir)) {
            kept.push(r);
        }
    }
    kept
}

/// Whether `b` is the same ring as `a`, or deeper in the tube `a` is
/// the mouth of. Two rings side by side around one center, such as a
/// bore and the outside of its barrel, are both kept.
fn within(a: &Circle, b: &Circle, dir: Vec3) -> bool {
    let d = a.center - b.center;
    let behind = d.dot(dir);
    let aside = (d - dir * behind).length();
    let same = (a.radius - b.radius).abs() <= a.radius * 0.05;
    match behind <= a.radius * 0.25 {
        true => same && aside <= a.radius * 0.1,
        false => behind <= a.radius * 10.0 && aside <= a.radius * 0.35,
    }
}

fn open(soup: &Soup, c: &Circle, dir: Vec3, size: f32) -> Opening {
    let slack = size * 5e-4;
    let hits = soup.ray(c.center, dir);
    let depth = hits.iter().rev().map(|h| -h.0).find(|d| *d >= -slack);
    let rim = nearest(soup, c.center + dir.any_orthonormal_vector() * c.radius);
    let (material, bone) = rim.map(|n| (n.material, n.bone)).unwrap_or_default();
    let round = |v: f32| tidy(Vec3::splat(v))[0];
    Opening {
        center: tidy(c.center),
        direction: tidy(dir),
        tilt: round(c.tilt),
        radius: round(c.radius),
        corners: c.corners,
        error: round(c.error),
        depth: depth.map(|d| round(d.max(0.0))),
        open: !hits.iter().any(|h| h.0 > slack),
        material,
        bone,
    }
}
