use crate::bake::plan::Plan;
use crate::bake::reach::Now;

/// What is placed at once: each limb, each chain, and every other bone by
/// itself. All bones of a row then need what one of them does.
pub fn rows(plan: &Plan<'_>, limbs: &[Now], needs: &mut [Vec<usize>], t: f64) -> Vec<Vec<usize>> {
    let bent = plan.limbs.iter().zip(limbs);
    let bent = bent.map(|(l, now)| (l.members.clone(), now.on(l).into_iter().collect()));
    let hung = plan.chains.iter().map(|c| {
        let mut bones = c.bones.clone();
        bones.sort_unstable();
        (bones, c.needs(t).collect())
    });
    let rows: Vec<(Vec<usize>, Vec<usize>)> = bent.chain(hung).collect();
    let mut out: Vec<Vec<usize>> = Vec::new();
    for i in 0..needs.len() {
        match rows.iter().find(|r| r.0.contains(&i)) {
            None => out.push(vec![i]),
            Some((row, all)) if row[0] == i => {
                let mut all = all.clone();
                for &m in row {
                    // One that is placed later in the row is as good as a circle.
                    let outside = |n: &usize| *n > m || !row.contains(n);
                    all.extend(needs[m].iter().copied().filter(outside));
                }
                row.iter().for_each(|&m| needs[m].clone_from(&all));
                out.push(row.clone());
            }
            _ => {}
        }
    }
    out
}
