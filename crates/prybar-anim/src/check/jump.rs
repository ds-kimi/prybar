use super::{found, Check, Finding};
use crate::beats::off;
use crate::{Clip, Known};

/// Units and degrees between two frames that can be seen as a jump.
const LEAST: (f64, f64) = (2.0, 25.0);
/// Times the motion of the frames around it. A kick has a frame of return
/// after it that is almost as fast; a jump has none.
const TIMES: f64 = 6.0;

/// Each bone on its parent, so what hangs from a jumping bone is quiet.
pub fn jump(k: &Known, clip: &Clip, _: Option<usize>) -> Vec<Finding> {
    let mut out = Vec::new();
    for (i, parent) in k.parents.iter().enumerate() {
        let path = clip.seen(i, *parent);
        let steps: Vec<(f64, f64)> = path.windows(2).map(|p| off(&p[0], &p[1])).collect();
        for (f, s) in steps.iter().enumerate() {
            let around = [f.checked_sub(1), Some(f + 1)];
            let around = around.into_iter().flatten().filter_map(|f| steps.get(f));
            let most = around.fold((0.0f64, 0.0f64), |a, b| (a.0.max(b.0), a.1.max(b.1)));
            // The first and last step have one neighbour only: a shot
            // starts with its kick.
            if f == 0 || f + 1 == steps.len() {
                continue;
            }
            let hint = "moves this much between two frames and hardly before or after: ease it, or start what it follows where it is";
            if s.0 > LEAST.0 && s.0 > most.0 * TIMES {
                out.push(found(
                    (k, clip),
                    Check::Jump,
                    (i, f + 1),
                    (s.0, "units"),
                    hint,
                ));
            } else if s.1 > LEAST.1 && s.1 > most.1 * TIMES {
                out.push(found(
                    (k, clip),
                    Check::Jump,
                    (i, f + 1),
                    (s.1, "degrees"),
                    hint,
                ));
            }
        }
    }
    out
}
