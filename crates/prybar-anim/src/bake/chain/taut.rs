use super::Chain;
use crate::bake::plan::Plan;

/// Units the pins may be off without a word.
const LITTLE: f64 = 0.05;

/// What to tell about chains whose pins are too far apart, or too close, for the bones between.
pub fn taut(plan: &Plan<'_>, most: &[(f64, f64)]) -> Vec<String> {
    let one = |(c, &(units, t)): (&Chain, &(f64, f64))| {
        let name = &plan.bones[c.bones[0]].name;
        (units > LITTLE).then(|| {
            format!(
                "the pins of the chain from {name:?} on do not fit it at {t:.2} s: two are \
                 {units:.2} units too far apart, or too close, for the bones between them, \
                 whose lengths change. Move them, or pin other bones"
            )
        })
    };
    plan.chains.iter().zip(most).filter_map(one).collect()
}
