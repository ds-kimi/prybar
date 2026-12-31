use super::Known;
use crate::rig::{Role, Together};

/// The loose parts of a model: what leads each group and what goes with it.
pub(crate) struct Loose {
    pub head: usize,
    pub parts: Vec<usize>,
    /// The hand that carries it.
    pub hand: Option<usize>,
}

pub(crate) fn loose(k: &Known) -> Vec<Loose> {
    let index = |n: &String| k.bone(n);
    let body = |t: &&Together| k.bone(&t.to).is_some_and(|i| k.rig.bones[i].role.is_some());
    let (carried, groups): (Vec<&Together>, Vec<&Together>) = k.rig.follow.iter().partition(body);
    let mut out: Vec<Loose> = Vec::new();
    for g in groups {
        let Some(head) = k.bone(&g.to) else { continue };
        let parts = g.bones.iter().filter_map(index).collect();
        let hand = None;
        out.push(Loose { head, parts, hand });
    }
    for c in carried {
        let hand = k
            .bone(&c.to)
            .filter(|&i| k.rig.bones[i].role == Some(Role::Hand));
        for head in c.bones.iter().filter_map(index) {
            match out.iter_mut().find(|l| l.head == head) {
                Some(l) => l.hand = hand,
                None => out.push(Loose {
                    head,
                    parts: Vec::new(),
                    hand,
                }),
            }
        }
    }
    out
}

/// What each bone is on: its parent, or the loose part that leads it.
pub(crate) fn carriers(k: &Known) -> Vec<Option<usize>> {
    let mut on = k.parents.clone();
    for l in loose(k) {
        l.parts.iter().for_each(|&p| on[p] = Some(l.head));
    }
    on
}
