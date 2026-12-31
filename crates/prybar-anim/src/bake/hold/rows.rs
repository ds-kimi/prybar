use crate::bake::plan::Plan;
use crate::bake::reach::Now;

/// What is placed at once: each limb, and every other bone by itself. All
/// bones of a limb then need what one of them does.
pub fn rows(plan: &Plan<'_>, limbs: &[Now], needs: &mut [Vec<usize>]) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for i in 0..needs.len() {
        let limb = plan.limbs.iter().position(|l| l.members.contains(&i));
        let Some(l) = limb else {
            rows.push(vec![i]);
            continue;
        };
        let limb = &plan.limbs[l];
        if limb.members[0] != i {
            continue;
        }
        let mut all: Vec<usize> = limbs[l].on(limb).into_iter().collect();
        for &m in &limb.members {
            // One that is placed later in the row is as good as a circle.
            let outside = |n: &usize| *n > m || !limb.members.contains(n);
            all.extend(needs[m].iter().copied().filter(outside));
        }
        limb.members.iter().for_each(|&m| needs[m].clone_from(&all));
        rows.push(limb.members.clone());
    }
    rows
}
