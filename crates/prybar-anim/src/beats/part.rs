use serde::Serialize;

use super::split::{keys, off, Tolerance, LEAST};
use super::{round, Span, Time};
use crate::known::loose;
use crate::math::{turned, Rigid};
use crate::rig::{short, Role};
use crate::{Clip, Known};

/// More would be a list, not a table.
const MOST: usize = 12;

/// A bone and what it does.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Part {
    pub bone: String,
    /// What its motion is relative to. The model when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    /// Bones that do exactly the same.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub with: Vec<String>,
    pub beats: Vec<Beat>,
}

/// From one key pose to the next.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Beat {
    #[serde(flatten)]
    pub span: Span,
    /// It stays where it is.
    pub hold: bool,
    /// From the beginning of the beat to its end.
    pub units: f64,
    pub degrees: f64,
    /// The axis it turns around, in the model or in what it is on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub axis: Option<[f64; 3]>,
    /// How far it then is from where the clip began.
    pub away: f64,
    pub away_degrees: f64,
}

/// How much a bone moves, which it is, what it is on, its path, and those
/// that do the same.
type Moved = (f64, usize, Option<usize>, Vec<Rigid>, Vec<String>);

/// The parts that move most.
pub(super) fn parts(k: &Known, clip: &Clip, time: &Time) -> Vec<Part> {
    let mut found: Vec<Moved> = Vec::new();
    for (i, on) in worth(k) {
        let path = clip.seen(i, on);
        let most = Tolerance::of(&path).1;
        let much = (most.units / LEAST.units).max(most.degrees / LEAST.degrees);
        if much < 1.0 {
            continue;
        }
        let same = |f: &Vec<Rigid>| f.iter().zip(&path).all(|(a, b)| alike(a, b));
        let name = k.rig.bones[i].name.clone();
        match found.iter_mut().find(|f| f.2 == on && same(&f.3)) {
            Some(f) => f.4.push(name),
            None => found.push((much, i, on, path, Vec::new())),
        }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.truncate(MOST);
    let one = |(_, i, on, path, with): Moved| Part {
        bone: k.rig.bones[i].name.clone(),
        on: on.map(|o| k.rig.bones[o].name.clone()),
        with,
        beats: cut(&path, time),
    };
    found.into_iter().map(one).collect()
}

fn alike(a: &Rigid, b: &Rigid) -> bool {
    let (units, degrees) = off(a, b);
    units < 1.5 && degrees < 1.0
}

/// Bones to look at and what to see them from: loose parts on the one that
/// leads them, hands, feet, hips and head in the model, hinges and slides on
/// what carries them; all bones when there is none of these.
fn worth(k: &Known) -> Vec<(usize, Option<usize>)> {
    let mut out: Vec<(usize, Option<usize>)> = Vec::new();
    for l in loose(k) {
        out.push((l.head, None));
        out.extend(l.parts.iter().map(|&p| (p, Some(l.head))));
    }
    for role in [Role::Hand, Role::Foot, Role::Pelvis, Role::Head] {
        out.extend(k.with_role(role).into_iter().map(|i| (i, None)));
    }
    for m in &k.rig.moves {
        let on = m.on.as_ref().and_then(|o| k.bone(o));
        let body = |i: &usize| k.rig.bones[*i].role.is_some();
        out.extend(k.bone(&m.bone).filter(|i| !body(i)).map(|i| (i, on)));
    }
    if out.is_empty() {
        out.extend(k.parents.iter().copied().enumerate());
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|b| seen.insert(b.0));
    out
}

/// One beat between every two keys; holds next to each other are one.
fn cut(path: &[Rigid], time: &Time) -> Vec<Beat> {
    let t = Tolerance::of(path).0;
    let still = |a: usize, b: usize| t.over(&path[a], &path[b]) < 1.0;
    let mut ends: Vec<(usize, usize)> = Vec::new();
    for two in keys(path, t).windows(2) {
        match ends.last_mut() {
            Some(l) if still(l.0, l.1) && still(two[0], two[1]) && still(l.0, two[1]) => {
                l.1 = two[1]
            }
            _ => ends.push((two[0], two[1])),
        }
    }
    let one = |(a, b): (usize, usize)| {
        let (units, degrees) = off(&path[a], &path[b]);
        let (away, away_degrees) = off(&path[0], &path[b]);
        let axis = turned(path[b].rot * path[a].rot.conjugate()).0;
        Beat {
            span: time.span(a, b),
            hold: still(a, b),
            units: round(units, 100.0),
            degrees: round(degrees, 10.0),
            axis: (degrees >= LEAST.degrees && !still(a, b)).then(|| short(axis)),
            away: round(away, 100.0),
            away_degrees: round(away_degrees, 10.0),
        }
    };
    ends.into_iter().map(one).collect()
}
