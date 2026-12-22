use std::collections::{HashMap, HashSet};

/// How many of `families` fit in `max` materials, at least one, and the
/// materials they need. Slots that wear the same in the families kept are
/// one, and each slot needs a skin 0 material of its own: a copy when it
/// is not the only one.
pub fn fitting(slots: &[Vec<usize>], families: usize, max: usize) -> (usize, usize) {
    let first: HashSet<usize> = slots.iter().map(|s| s[0]).collect();
    let mut others = HashSet::new();
    // Which slots are still the same, one family after the other.
    let mut group = vec![0; slots.len()];
    let mut best = (1, first.len());
    for f in 0..families {
        let mut groups = HashMap::new();
        for (slot, group) in slots.iter().zip(&mut group) {
            let next = groups.len();
            *group = *groups.entry((*group, slot[f])).or_insert(next);
        }
        let worn = slots.iter().map(|s| s[f]);
        others.extend(worn.filter(|m| !first.contains(m)));
        let used = groups.len() + others.len();
        if f > 0 && used > max {
            break;
        }
        best = (f + 1, used);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::fitting;

    #[test]
    fn copies_count_only_for_the_skins_kept() {
        let slots: Vec<Vec<usize>> = (0..40).map(|i| vec![0, 0, i + 1]).collect();
        assert_eq!(fitting(&slots, 3, 32), (2, 1));
        assert_eq!(fitting(&slots, 3, 80), (3, 80));
        let plain: Vec<Vec<usize>> = (0..40).map(|i| vec![i]).collect();
        assert_eq!(fitting(&plain, 1, 32), (1, 40));
        assert_eq!(fitting(&[], 1, 32), (1, 0));
    }
}
