use super::Limb;
use crate::bake::plan::Plan;

/// Units an end may stay off its goal without a word.
const SHORT: f64 = 0.05;

/// What to tell about limbs that did not get there. `most` is the furthest
/// each was off, and when.
pub fn short(plan: &Plan<'_>, most: &[(f64, f64)]) -> Vec<String> {
    let far = |(l, &(units, t)): (&Limb, &(f64, f64))| {
        let (name, root) = (&plan.bones[l.end()].name, &plan.bones[l.joints[0]].name);
        (units > SHORT).then(|| {
            format!(
                "{name:?} stays {units:.2} units short of its goal at {t:.2} s: the bones from \
                 {root:?} on are not long enough, or cannot fold that much. Bring the goal \
                 closer, move {root:?} or what it hangs on, or give a \"root\" further up"
            )
        })
    };
    plan.limbs.iter().zip(most).filter_map(far).collect()
}
