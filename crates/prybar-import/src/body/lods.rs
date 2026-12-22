use prybar_gltf::convention::Record;

use super::Part;
use crate::limits::MAX_LODS;

/// The distance each LOD takes over at, LOD 0 first: the recorded one,
/// else 10 past the level before it. A recorded shadow LOD (negative)
/// stays the last level, as studiomdl wants it: levels added after it
/// move in front of it, in `parts` too.
pub fn distances(parts: &mut [Part], record: Option<&Record>) -> Vec<f32> {
    let mut known = record.map_or(Vec::new(), |r| r.lods.clone());
    let levels = parts
        .iter()
        .flat_map(|p| &p.choices)
        .flat_map(|c| c.levels.keys());
    let last = levels.copied().filter(|&l| l < MAX_LODS).max().unwrap_or(0);
    let shadow = known
        .len()
        .checked_sub(1)
        .filter(|&s| known[s] < 0.0 && s < last);
    if let Some(shadow) = shadow {
        known.pop();
        move_last(parts, shadow, last);
    }
    let far = known.iter().copied().fold(0.0, f32::max);
    let past = |n: usize| (n + 1).saturating_sub(known.len().max(1)) as f32;
    let distance = |n| match known.get(n) {
        _ if shadow.is_some() && n == last => -1.0,
        Some(&d) => d,
        None => far + past(n) * 10.0,
    };
    (0..=last).map(distance).collect()
}

/// Makes level `shadow` the `last` one; those between move up.
fn move_last(parts: &mut [Part], shadow: usize, last: usize) {
    for choice in parts.iter_mut().flat_map(|p| &mut p.choices) {
        let moved = |(n, nodes): (usize, Vec<usize>)| match n {
            n if n == shadow => (last, nodes),
            n if n > shadow && n <= last => (n - 1, nodes),
            n => (n, nodes),
        };
        let levels = std::mem::take(&mut choice.levels);
        choice.levels = levels.into_iter().map(moved).collect();
    }
}
