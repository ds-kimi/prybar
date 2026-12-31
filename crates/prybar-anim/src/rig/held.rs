use serde::Serialize;

use super::{poses::Shown, under, BoneInfo};
use crate::math::{angle, Rigid};

/// Units and degrees two bones may drift and still go together.
const DRIFT: (f64, f64) = (0.05, 1.0);

/// Bones that go where `to` goes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Together {
    pub bones: Vec<String>,
    pub to: String,
    /// The part of all frames in which each does, from 0 to 1.
    pub share: Vec<f64>,
}

type Group = Vec<(usize, f64)>;

/// Loose bones grouped under the one most of them go with, and that one
/// under what carries it, such as a hand.
pub fn together(bones: &[BoneInfo], parents: &[Option<usize>], shown: &Shown) -> Vec<Together> {
    let part = |b: usize, top: usize| b == top || under(b, top, parents);
    let body = |top: usize| (0..bones.len()).any(|b| bones[b].role.is_some() && part(b, top));
    let loose = (0..bones.len()).filter(|&i| parents[i].is_none() && !body(i));
    let mut groups = groups(loose.collect(), shown);
    for i in 0..groups.len() {
        let head = groups[i].0;
        let rest = (0..bones.len()).filter(|&b| bones[b].role.is_some());
        let all = rest.map(|b| (b, share(&shown.seen(head, Some(b)))));
        let best = all.reduce(|a, b| if b.1 > a.1 { b } else { a });
        if let Some((to, share)) = best.filter(|b| b.1 >= 0.5) {
            groups.push((to, vec![(head, share)]));
        }
    }
    let entry = |(to, list): &(usize, Group)| Together {
        bones: list.iter().map(|l| bones[l.0].name.clone()).collect(),
        to: bones[*to].name.clone(),
        share: list.iter().map(|l| (l.1 * 100.0).round() / 100.0).collect(),
    };
    let some = groups.iter().filter(|g| !g.1.is_empty());
    some.map(entry).collect()
}

/// Each head with what goes with it, the largest group first; a bone
/// that goes with none is a head on its own.
fn groups(mut left: Vec<usize>, shown: &Shown) -> Vec<(usize, Group)> {
    let with = |to: usize, left: &[usize]| -> Group {
        let others = left.iter().filter(|&&b| b != to);
        let all = others.map(|&b| (b, share(&shown.seen(b, Some(to)))));
        all.filter(|b| b.1 >= 0.5).collect()
    };
    let weight = |g: &Group| g.iter().map(|b| b.1).sum::<f64>();
    // Groups only lose the bones already taken, so what each pair shares
    // is worked out once.
    let mut all: Vec<(usize, Group)> = left.iter().map(|&to| (to, with(to, &left))).collect();
    let mut out = Vec::new();
    while !left.is_empty() {
        all.retain(|g| left.contains(&g.0));
        for g in &mut all {
            g.1.retain(|b| left.contains(&b.0));
        }
        // The first of equals: model makers put the main part first.
        let more = |a: &(usize, Group), b: &(usize, Group)| weight(&b.1) > weight(&a.1) + 1e-9;
        let best = all.iter().reduce(|a, b| if more(a, b) { b } else { a });
        let Some(best) = best.cloned() else { break };
        left.retain(|b| *b != best.0 && best.1.iter().all(|g| g.0 != *b));
        out.push(best);
    }
    out
}

/// The part of `seen` in which a bone is at the same place, for the best
/// of a few places it is at.
fn share(seen: &[Rigid]) -> f64 {
    let step = seen.len().div_ceil(12).max(1);
    let near = |a: &Rigid, b: &Rigid| {
        a.pos.distance(b.pos) <= DRIFT.0 && angle(a.rot.conjugate() * b.rot) <= DRIFT.1
    };
    let count = |at: &Rigid| seen.iter().filter(|s| near(at, s)).count();
    let most = seen.iter().step_by(step).map(count).max();
    most.map_or(0.0, |n| n as f64 / seen.len() as f64)
}
