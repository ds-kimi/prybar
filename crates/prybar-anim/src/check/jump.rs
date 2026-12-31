use super::{found, Check, Finding};
use crate::beats::off;
use crate::known::carriers;
use crate::{Clip, Known};

/// Units and degrees between two frames that can be seen as a jump. A slide
/// that springs back does about 2.5 units in one frame.
const LEAST: (f64, f64) = (3.0, 25.0);
/// Times the motion of the frames around it. A kick has a frame of return
/// after it that is almost as fast; a jump has none.
const TIMES: f64 = 6.0;

/// Each bone on what carries it, so what goes with a jumping one is quiet.
pub fn jump(k: &Known, clip: &Clip, _: Option<usize>) -> Vec<Finding> {
    let hint = "moves this much between two frames and hardly before or after: ease it, or start what it follows where it is";
    let mut out = Vec::new();
    for (i, parent) in carriers(k).iter().enumerate() {
        let path = clip.seen(i, *parent);
        let steps: Vec<(f64, f64)> = path.windows(2).map(|p| off(&p[0], &p[1])).collect();
        // The first and last step have one neighbour only: a shot starts
        // with its kick.
        for (f, s) in steps.windows(3).enumerate() {
            if let Some(amount) = alone(s) {
                out.push(found((k, clip), Check::Jump, (i, f + 2), amount, hint));
            }
        }
    }
    out
}

/// The middle one of three steps, when it is far larger than the others.
fn alone(s: &[(f64, f64)]) -> Option<(f64, &'static str)> {
    let most = (s[0].0.max(s[2].0), s[0].1.max(s[2].1));
    if s[1].0 > LEAST.0 && s[1].0 > most.0 * TIMES {
        return Some((s[1].0, "units"));
    }
    (s[1].1 > LEAST.1 && s[1].1 > most.1 * TIMES).then_some((s[1].1, "degrees"))
}
