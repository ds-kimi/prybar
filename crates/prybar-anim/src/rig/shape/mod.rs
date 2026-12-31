mod length;

use super::{under, BoneInfo, Role, Side};
use length::{length, longest};

/// Gives roles to hands and feet whose names say nothing: a hand is what
/// three or more jointed fingers hang on, a foot ends one of two mirrored
/// chains on the ground.
pub fn guess(bones: &mut [BoneInfo], parents: &[Option<usize>]) {
    if bones.iter().any(|b| b.role.is_some()) {
        return;
    }
    let children = |i: usize| (0..parents.len()).filter(move |&c| parents[c] == Some(i));
    let above = |i: usize| parents[i].and_then(|p| Some((p, parents[p]?)));
    let jointed = |i: usize| {
        children(i)
            .filter(|&c| children(c).next().is_some())
            .count()
    };
    let hands = (0..bones.len()).filter(|&i| above(i).is_some() && jointed(i) >= 3);
    // A chest has as many: but its neck and arms are longer than its spine.
    let hands = hands.filter(|&i| longest(bones, i, parents) < length(bones, i, parents) * 1.2);
    for hand in hands.collect::<Vec<_>>() {
        for finger in (0..bones.len()).filter(|&b| under(b, hand, parents)) {
            set(bones, finger, Role::Finger, hand);
        }
        let roles = [Role::Hand, Role::Forearm, Role::UpperArm];
        limb(bones, above(hand), hand, roles);
    }
    let ends = |i: &usize| children(*i).next().is_none() && above(*i).is_some();
    let ends: Vec<usize> = (0..bones.len()).filter(ends).collect();
    for foot in feet(bones, ends) {
        let roles = [Role::Foot, Role::Calf, Role::Thigh];
        limb(bones, above(foot), foot, roles);
    }
}

/// Those of `ends` that are on the ground and have a twin on the other
/// side.
fn feet(bones: &[BoneInfo], mut ends: Vec<usize>) -> Vec<usize> {
    let z = |b: &BoneInfo| b.at[2];
    let low = bones.iter().map(z).fold(f64::INFINITY, f64::min);
    let high = bones.iter().map(z).fold(f64::NEG_INFINITY, f64::max);
    let near = (high - low) * 0.1;
    ends.retain(|&i| bones[i].role.is_none() && near > 0.0 && z(&bones[i]) - low <= near);
    let twin = |a: usize, b: usize| {
        let (a, b) = (bones[a].at, bones[b].at);
        let apart = (a[0] + b[0]).abs().max((a[1] - b[1]).abs());
        a[0].abs() > near / 2.0 && apart <= near
    };
    let paired = |&&a: &&usize| ends.iter().any(|&b| a != b && twin(a, b));
    ends.iter().filter(paired).copied().collect()
}

fn limb(bones: &mut [BoneInfo], above: Option<(usize, usize)>, end: usize, roles: [Role; 3]) {
    let Some((middle, top)) = above else { return };
    for (bone, role) in [end, middle, top].into_iter().zip(roles) {
        set(bones, bone, role, end);
    }
}

/// Models look down -Y, so their left is +X.
fn set(bones: &mut [BoneInfo], i: usize, role: Role, end: usize) {
    let left = bones[end].at[0] > 0.0;
    let bone = &mut bones[i];
    (bone.role, bone.guessed) = (Some(role), true);
    bone.side = Some(if left { Side::Left } else { Side::Right });
}
