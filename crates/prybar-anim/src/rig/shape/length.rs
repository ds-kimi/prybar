use glam::DVec3;

use super::BoneInfo;

/// From the bone above to bone `i`.
pub fn length(bones: &[BoneInfo], i: usize, parents: &[Option<usize>]) -> f64 {
    let at = |i: usize| DVec3::from_array(bones[i].at);
    parents[i].map_or(0.0, |p| at(p).distance(at(i)))
}

/// The longest way down from bone `top`. Parents come first in the list.
pub fn longest(bones: &[BoneInfo], top: usize, parents: &[Option<usize>]) -> f64 {
    let mut ways = vec![None; bones.len()];
    ways[top] = Some(0.0);
    for i in top + 1..bones.len() {
        let above = parents[i].and_then(|p| ways[p]);
        ways[i] = above.map(|w: f64| w + length(bones, i, parents));
    }
    ways.into_iter().flatten().fold(0.0, f64::max)
}
