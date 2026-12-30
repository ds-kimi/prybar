use std::str::FromStr;

use glam::Vec3;
use serde::Serialize;

use super::soup::{Soup, Tri};
use crate::marker::tidy;
use crate::view::Angle;

/// Surfaces reported per probe, nearest to the viewer first.
const MAX_HITS: usize = 24;

/// A spot of an exact view, in the units its ruler shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Probe {
    pub view: Angle,
    /// Model coordinates along the picture's bottom edge and up its side.
    pub at: [f32; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProbeReport {
    pub view: &'static str,
    /// The spot by the axes it was read as, such as `y=1.05 z=4.3`.
    pub at: String,
    /// Every surface along the line of sight, nearest first; empty when
    /// the line misses the model.
    pub hits: Vec<Hit>,
    /// How many there are, when more than listed.
    pub total: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hit {
    pub position: [f32; 3],
    /// Of the flat triangle, toward the viewer.
    pub normal: [f32; 3],
    pub material: String,
    pub bone: String,
}

impl FromStr for Probe {
    type Err = String;

    /// `<view>:<across>,<up>`, such as `+x:1.05,4.3`.
    fn from_str(s: &str) -> Result<Self, String> {
        let bad = || {
            format!("Probe `{s}`: expected `<view>:<across>,<up>` such as `+x:1.05,4.3`, in the units of that view's ruler")
        };
        let (view, at) = s.split_once(':').ok_or_else(bad)?;
        let view: Angle = view.parse()?;
        let (a, u) = at.split_once(',').ok_or_else(bad)?;
        let num = |t: &str| t.trim().parse::<f32>().ok().filter(|v| v.abs() < 1e7);
        match (view.exact(), num(a), num(u)) {
            (Some(_), Some(a), Some(u)) => Ok(Self { view, at: [a, u] }),
            _ => Err(bad()),
        }
    }
}

fn letter(v: Vec3) -> &'static str {
    ["x", "y", "z"][v.abs().max_position().min(2)]
}

/// Looks along the view's line of sight at the spot.
pub fn look(soup: &Soup, p: &Probe) -> ProbeReport {
    let axes = p.view.exact().map_or([Vec3::Z, Vec3::X, Vec3::Y], |r| r.3);
    let [back, right, up] = axes;
    let from = right.abs() * p.at[0] + up.abs() * p.at[1];
    let mut hits = Vec::new();
    let mut last = f32::MIN;
    for (t, tri) in soup.ray(from, -back) {
        // Neighbours sharing the edge that was hit are one surface.
        if t - last <= 1e-3 {
            continue;
        }
        last = t;
        hits.push(hit(from - back * t, tri, back));
    }
    let total = hits.len();
    hits.truncate(MAX_HITS);
    ProbeReport {
        view: p.view.name(),
        at: format!("{}={} {}={}", letter(right), p.at[0], letter(up), p.at[1]),
        hits,
        total,
    }
}

fn hit(at: Vec3, t: &Tri, back: Vec3) -> Hit {
    let n = (t.p[1] - t.p[0]).cross(t.p[2] - t.p[0]).normalize_or_zero();
    Hit {
        position: tidy(at),
        normal: tidy(if n.dot(back) < 0.0 { -n } else { n }),
        material: t.material.to_owned(),
        bone: t.bone.to_owned(),
    }
}
