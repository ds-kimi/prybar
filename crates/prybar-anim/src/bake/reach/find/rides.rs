use glam::DVec3;

use crate::math::Rigid;

/// For each member of a limb the joint it goes with and how much of the
/// turn of the end it shares. From the pose at rest, so nothing changes
/// sides while the limb moves. `shares` are members off the row of joints.
pub fn rides(
    rest: &[Rigid],
    joints: &[usize],
    members: &[usize],
    shares: impl Fn(usize) -> bool,
) -> Vec<(usize, f64)> {
    let row: Vec<DVec3> = joints.iter().map(|&j| rest[j].pos).collect();
    let mut on = 0;
    let one = |&m: &usize| {
        on = joints.iter().position(|&j| j == m).unwrap_or(on);
        if !shares(m) {
            return (on, 0.0);
        }
        let on = carrier(&row, rest[m].pos);
        let last = on + 2 == row.len();
        let share = part((row[on], row[on + 1]), rest[m].pos);
        (on, if last { share } else { 0.0 })
    };
    members.iter().map(one).collect()
}

/// The long bone something is on, whatever its parent is: bones that share
/// the turn of a forearm often hang on the upper arm. The last one at a
/// joint between two.
fn carrier(own: &[DVec3], pos: DVec3) -> usize {
    let off = |i: usize| {
        let (from, to) = (own[i], own[i + 1]);
        pos.distance(from.lerp(to, part((from, to), pos)))
    };
    let near = |a: usize, b: usize| if off(b) <= off(a) + 1e-3 { b } else { a };
    (0..own.len() - 1).reduce(near).unwrap_or(0)
}

/// How far along a long bone, 0 to 1.
fn part((from, to): (DVec3, DVec3), pos: DVec3) -> f64 {
    let line = to - from;
    let far = (pos - from).dot(line) / line.length_squared().max(1e-12);
    far.clamp(0.0, 1.0)
}
