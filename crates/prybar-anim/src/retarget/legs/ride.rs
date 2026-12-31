use crate::bake::rides as shares;
use crate::retarget::body::{Body, Named};
use crate::retarget::rest::Rest;
use crate::rig::{under, Role};

/// A bone that shares the turn of a hand or a foot.
pub struct Ride {
    pub bone: usize,
    /// The bone it is on, and the last long one and the end of that limb.
    pub bones: [usize; 3],
    pub share: f64,
}

/// Those of all limbs, by where they are at rest: some hang on the upper arm
/// and are on the lower.
pub fn rides(body: &Body, rest: &Rest, named: &[Named], parents: &[Option<usize>]) -> Vec<Ride> {
    let mut out = Vec::new();
    for l in body.arms.iter().chain(&body.legs) {
        let Some(joints) = l.joints else { continue };
        let twist = |&i: &usize| named[i].0 == Some(Role::Twist) && under(i, joints[0], parents);
        let bones: Vec<usize> = (0..named.len()).filter(twist).collect();
        let on = shares(&rest.pose, &joints, &bones, |_| true);
        let ride = |(bone, (on, share)): (usize, (usize, f64))| Ride {
            bone,
            bones: [joints[on], joints[1], joints[2]],
            share,
        };
        out.extend(bones.into_iter().zip(on).map(ride));
    }
    out
}
