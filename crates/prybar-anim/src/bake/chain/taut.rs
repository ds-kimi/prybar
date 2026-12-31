use super::{Chain, Moving};
use crate::bake::plan::Plan;

/// Units the pins may be off without a word.
const LITTLE: f64 = 0.05;

/// Two pins next to each other that the bones between them do not reach.
#[derive(Debug, Clone, Copy, Default)]
pub struct Unfit {
    /// Units.
    pub by: f64,
    /// Too close rather than too far apart.
    pub close: bool,
    /// Which bones of the row they hold.
    pub pins: [usize; 2],
}

/// Keeps the worst of each chain, and when it was.
pub fn tauter(most: &mut [(Unfit, f64)], now: &[Option<Moving>], t: f64) {
    for (most, now) in most.iter_mut().zip(now) {
        let now = now.as_ref().map(|c| c.short);
        if let Some(now) = now.filter(|n| n.by > most.0.by) {
            *most = (now, t);
        }
    }
}

/// What to tell about chains whose pins are too far apart, or too close, for the bones between.
pub fn taut(plan: &Plan<'_>, most: &[(Unfit, f64)]) -> Vec<String> {
    let one = |(c, &(u, t)): (&Chain, &(Unfit, f64))| {
        let [a, b] = u.pins.map(|i| {
            let bone = c.bones.get(i).map(|&b| &plan.bones[b].name);
            bone.map_or_else(|| "the tip".into(), |n| format!("{n:?}"))
        });
        let how = if u.close { "close" } else { "far apart" };
        (u.by > LITTLE).then(|| {
            format!(
                "the pins of {a} and {b} do not fit their chain at {t:.2} s: they are {:.2} \
                 units too {how} for the bones between them, whose lengths change. Move one of \
                 the two, or pin another bone",
                u.by
            )
        })
    };
    plan.chains.iter().zip(most).filter_map(one).collect()
}
