use super::{found, Check, Finding};
use crate::beats::off;
use crate::known::carriers;
use crate::rig::Role;
use crate::{Clip, Known};

/// Units and degrees that show when a clip starts again.
const GAP: (f64, f64) = (0.4, 4.0);
/// And that count as another place.
const AWAY: (f64, f64) = (0.75, 8.0);

/// Compared with the steps next to the seam: some loops leave out the frame
/// that would be the first again.
pub fn loop_gap(k: &Known, clip: &Clip, _: Option<usize>) -> Vec<Finding> {
    let n = clip.world.len();
    if !clip.looping || n < 3 {
        return Vec::new();
    }
    let one = |(i, on): (usize, Option<usize>)| {
        let p = clip.seen(i, on);
        let (gap, a, b) = (
            off(&p[n - 1], &p[0]),
            off(&p[0], &p[1]),
            off(&p[n - 2], &p[n - 1]),
        );
        let hint = "is not where the loop begins when it ends: set \"loop\": true or give it the same key at both ends";
        let what = (Check::LoopGap, (i, n - 1));
        if gap.0 > GAP.0.max(2.0 * a.0.max(b.0)) {
            return Some(found((k, clip), what.0, what.1, (gap.0, "units"), hint));
        }
        (gap.1 > GAP.1.max(2.0 * a.1.max(b.1)))
            .then(|| found((k, clip), what.0, what.1, (gap.1, "degrees"), hint))
    };
    carriers(k)
        .into_iter()
        .enumerate()
        .filter_map(one)
        .collect()
}

/// When most of what moved is back at the end, the rest was forgotten.
pub fn not_back(k: &Known, clip: &Clip, _: Option<usize>) -> Vec<Finding> {
    let n = clip.world.len();
    if clip.looping || n < 3 {
        return Vec::new();
    }
    let (mut moved, mut out) = (0, Vec::new());
    // A body that walks ends somewhere else.
    let walks = !k.with_role(Role::Foot).is_empty();
    let bones = k.parents.iter().enumerate();
    for (i, parent) in bones.filter(|b| !walks || b.1.is_some()) {
        let p = clip.seen(i, *parent);
        let far = |o: (f64, f64)| o.0 > AWAY.0 || o.1 > AWAY.1;
        moved += usize::from(p.iter().any(|x| far(off(&p[0], x))));
        let end = off(&p[0], &p[n - 1]);
        if far(end) {
            let hint = "does not come back at the end, though most others do: repeat its first pose in a last key, or use \"end\": \"base\"";
            let amount = match end.0 > AWAY.0 {
                true => (end.0, "units"),
                false => (end.1, "degrees"),
            };
            out.push(found((k, clip), Check::NotBack, (i, n - 1), amount, hint));
        }
    }
    let few = out.len() * 5 <= moved;
    out.retain(|_| few);
    out
}
