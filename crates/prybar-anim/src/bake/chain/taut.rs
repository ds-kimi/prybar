use super::Chain;
use crate::bake::plan::Plan;

/// Units the pins may be too far apart without a word.
const LITTLE: f64 = 0.05;

/// What to tell about chains whose pins pull them longer than they are.
pub fn taut(plan: &Plan<'_>, most: &[(f64, f64)]) -> Vec<String> {
    let one = |(c, &(units, t)): (&Chain, &(f64, f64))| {
        let name = &plan.bones[c.bones[0]].name;
        (units > LITTLE).then(|| {
            format!(
                "the chain from {name:?} on is {units:.2} units too short for its pins at \
                 {t:.2} s and is stretched: bring them closer, or pin bones further apart"
            )
        })
    };
    plan.chains.iter().zip(most).filter_map(one).collect()
}
