use super::draw::{draw, strip};
use super::{Generated, GeneratedClip};
use crate::model::failure;

/// Puts every clip on the model `like`, draws it, and sorts them.
pub fn judge(out: &mut Generated, like: &str, progress: &(dyn Fn(&str) + Sync)) {
    let o = strip();
    for clip in &mut out.clips {
        progress(&format!("drawing seed {}", clip.seed));
        if let Err(e) = draw(clip, like, &o) {
            clip.picture = None;
            let input = format!("seed {} on {like}", clip.seed);
            out.failures.push(failure(&input, &e));
        }
    }
    out.clips.sort_by_key(worse);
}

/// Findings, then warnings, then the seed; last what did not go on it.
fn worse(c: &GeneratedClip) -> (bool, Option<(usize, usize)>, u32) {
    let count = c.made.as_ref().map(|m| (m.checks.len(), m.warnings.len()));
    (count.is_none(), count, c.seed)
}

#[cfg(test)]
mod tests {
    use super::GeneratedClip;

    #[test]
    fn the_lower_seed_wins_a_draw() {
        let clip = |seed| GeneratedClip {
            seed,
            ..GeneratedClip::default()
        };
        let mut all = [clip(3), clip(1), clip(2)];
        all.sort_by_key(super::worse);
        assert_eq!(all.map(|c| c.seed), [1, 2, 3]);
    }
}
