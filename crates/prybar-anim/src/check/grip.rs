use super::{found, Check, Finding};
use crate::beats::off;
use crate::known::{loose, Loose};
use crate::{Clip, Known};

/// Units and degrees a held thing may shift in a hand.
const SLIP: (f64, f64) = (0.6, 12.0);
/// Further off, the hand let go of it on purpose.
const LET_GO: f64 = 3.0;

/// The hand that carries a loose part through most of the model's sequences
/// and does not go along with it here.
pub fn lost(k: &Known, clip: &Clip, own: Option<usize>) -> Vec<Finding> {
    let one = |l: Loose| {
        let hand = l.hand?;
        let path = clip.seen(l.head, Some(hand));
        // What it shifts by itself in other sequences is how it is held.
        let seen = k.own((l.head, Some(hand)), own);
        let usual = |p| {
            seen.iter()
                .map(|s| off(s, p))
                .any(|o| o.0 < SLIP.0 && o.1 < SLIP.1)
        };
        let gone = path.iter().any(|p| off(&path[0], p).0 > LET_GO);
        if gone || !usual(&path[0]) {
            return None;
        }
        let f = path.iter().position(|p| !usual(p))?;
        let most = path.iter().map(|p| off(&path[0], p));
        let most = most.fold((0.0f64, 0.0f64), |a, b| (a.0.max(b.0), a.1.max(b.1)));
        let amount = match most.0 > SLIP.0 {
            true => (most.0, "units"),
            false => (most.1, "degrees"),
        };
        let name = &k.rig.bones[l.head].name;
        let hint = format!("holds {name}, which moves without it: move the hand along, or let the part follow the hand");
        Some(found((k, clip), Check::LostGrip, (hand, f), amount, hint))
    };
    loose(k).into_iter().filter_map(one).collect()
}

/// A loose part that hangs in the air: its group leaves and it does not move
/// at all.
pub fn left(k: &Known, clip: &Clip, _: Option<usize>) -> Vec<Finding> {
    let mut out = Vec::new();
    for l in loose(k) {
        let head = clip.seen(l.head, None);
        let away = |o: (f64, f64)| o.0 > 1.0 || o.1 > 8.0;
        let Some(f) = head.iter().position(|h| away(off(&head[0], h))) else {
            continue;
        };
        for &p in &l.parts {
            let path = clip.seen(p, None);
            if path
                .iter()
                .all(|x| off(&path[0], x).0 < 0.05 && off(&path[0], x).1 < 0.5)
            {
                let name = &k.rig.bones[l.head].name;
                let hint =
                    format!("stays in the air while {name} moves away: put it in \"follow\"");
                let far = path[f].pos.distance(head[f].pos);
                out.push(found(
                    (k, clip),
                    Check::LeftBehind,
                    (p, f),
                    (far, "units"),
                    hint,
                ));
            }
        }
    }
    out
}
