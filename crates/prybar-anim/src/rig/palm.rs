use glam::DVec3;
use serde::Serialize;

use super::{short, BoneInfo, Role, Side};

/// Two directions of a hand, in its own axes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Palm {
    pub fingers: [f64; 3],
    pub palm: [f64; 3],
}

/// Reads them off where the fingers begin: `None` without a side, or with
/// fewer than a thumb and two fingers.
pub fn palm(bones: &[BoneInfo], hand: usize, parents: &[Option<usize>]) -> Option<Palm> {
    let side = bones[hand]
        .side
        .filter(|_| bones[hand].role == Some(Role::Hand))?;
    let own = |i: usize| {
        let (a, b) = (&bones[hand], &bones[i]);
        let off = DVec3::from_array(b.at) - DVec3::from_array(a.at);
        let axes = [a.axes.x, a.axes.y, a.axes.z];
        DVec3::from_array(axes.map(|v| off.dot(DVec3::from_array(v))))
    };
    let finger = |i: &usize| parents[*i] == Some(hand) && bones[*i].role == Some(Role::Finger);
    let mut row: Vec<DVec3> = (0..bones.len()).filter(finger).map(own).collect();
    // The thumb begins nearest to the wrist, and is on the side of the index.
    row.sort_by(|a, b| a.length().total_cmp(&b.length()));
    let (thumb, row) = row.split_first().filter(|r| r.1.len() >= 2)?;
    let near = |a: &&DVec3, b: &&DVec3| a.distance(*thumb).total_cmp(&b.distance(*thumb));
    let (index, last) = (row.iter().min_by(near)?, row.iter().max_by(near)?);
    let along = row.iter().sum::<DVec3>().try_normalize()?;
    // Fingers ahead and the palm down, the thumb of the right hand is left.
    let up = along.cross(*index - *last).try_normalize()?;
    let palm = if side == Side::Right { -up } else { up };
    Some(Palm {
        fingers: short(along),
        palm: short(palm),
    })
}
