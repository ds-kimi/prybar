use std::collections::BTreeSet;

use crate::check::{found, Check, Finding};
use crate::rig::Limb;
use crate::{Clip, Known};
use glam::DVec3;

use super::sits::Wrist;

/// Seconds a wrist may be past what it can, and how much longer than in the
/// sequences of the model: a hand passes through odd poses, it does not work
/// in them.
const LONG: (f64, f64) = (0.4, 1.5);

/// Other sequences needed to know how a hand usually is.
const KNOWN: usize = 3;

/// The hand of a limb, what it is on, and how it sits there. `None` for a foot.
fn hand(k: &Known, l: &Limb) -> Option<(usize, usize, Wrist)> {
    let palm = DVec3::from_array(l.palm.as_ref()?.fingers);
    let (arm, hand) = (k.bone(&l.bones[1])?, k.bone(&l.bones[2])?);
    let w = Wrist::new(&k.shown.seen(hand, Some(arm)), palm.normalize_or_zero())?;
    Some((hand, arm, w))
}

/// For each sequence and limb, the seconds the model itself has a wrist past
/// what it can. One that is so all the time is held as long as it plays.
fn wrung(k: &Known) -> Vec<Vec<f64>> {
    let hands: Vec<_> = k.rig.limbs.iter().map(|l| hand(k, l)).collect();
    let long = |clip: &Clip, h: &Option<(usize, usize, Wrist)>| {
        let Some((hand, arm, w)) = h else { return 0.0 };
        let long = w.longest(&clip.seen(*hand, Some(*arm)), clip.fps).0;
        let all = long * clip.fps + 0.5 > clip.world.len() as f64;
        if all {
            f64::MAX
        } else {
            long
        }
    };
    let one = |s: usize| match Clip::of(k.ir, s) {
        Some(c) => hands.iter().map(|h| long(&c, h)).collect(),
        None => Vec::new(),
    };
    (0..k.ir.sequences.len()).map(one).collect()
}

/// A hand that works with its wrist wrung. Turn and bend of it may each be
/// fine: it is both at once, and for how long.
pub fn wrist(k: &Known, clip: &Clip, own: Option<usize>) -> Vec<Finding> {
    let others: BTreeSet<_> = k.shown.of.iter().filter(|s| Some(**s) != own).collect();
    if others.len() < KNOWN {
        return Vec::new();
    }
    let one = |(n, l): (usize, &Limb)| {
        let (hand, arm, w) = hand(k, l)?;
        let (long, from) = w.longest(&clip.seen(hand, Some(arm)), clip.fps);
        let as_long = |(s, of): (usize, &Vec<f64>)| {
            Some(s) != own && of.get(n).is_some_and(|o| o * LONG.1 >= long)
        };
        if long < LONG.0
            || k.wrung
                .get_or_init(|| wrung(k))
                .iter()
                .enumerate()
                .any(as_long)
        {
            return None;
        }
        let hint = "is twisted and bent at once for this long, more than a wrist can: let the forearm come from where the fingers point away from, with the elbow (\"roll\" of the reach) or the shoulder";
        let what = (Check::BentWrist, (hand, from));
        Some(found((k, clip), what.0, what.1, (long, "seconds"), hint))
    };
    k.rig.limbs.iter().enumerate().filter_map(one).collect()
}
