use glam::Quat;
use prybar_mdl::ir::{Animation, ModelIr, Pose};

/// The largest change of any stored pose, infinite when an animation, a
/// frame or a bone is missing.
pub fn moved(a: &ModelIr, b: &ModelIr) -> f32 {
    let sizes = |m: &ModelIr| -> Vec<Vec<usize>> {
        let frames = |x: &Animation| x.frames.iter().map(Vec::len).collect();
        m.animations.iter().map(frames).collect()
    };
    if sizes(a) != sizes(b) {
        return f32::INFINITY;
    }
    let all = |m: &ModelIr| -> Vec<Pose> {
        let frames = m.animations.iter().flat_map(|x| &x.frames);
        frames.flatten().copied().collect()
    };
    let (a, b) = (all(a), all(b));
    a.iter().zip(&b).map(far).fold(0.0, f32::max)
}

/// `f32::max` drops a NaN, so a destroyed pose would count as unchanged:
/// it is as far as can be, unless the original has it too.
fn far((p, q): (&Pose, &Pose)) -> f32 {
    let numbers = |p: &Pose| [&p.position[..], &p.quat[..]].concat();
    let (x, y) = (numbers(p), numbers(q));
    if x.iter().zip(&y).any(|(x, y)| x.is_nan() != y.is_nan()) {
        return f32::INFINITY;
    }
    let at = p.position.iter().zip(q.position);
    let at = at.map(|(x, y)| (x - y).abs()).fold(0.0, f32::max);
    let turn = Quat::from_array(p.quat).dot(Quat::from_array(q.quat));
    at.max(1.0 - turn.abs())
}

#[cfg(test)]
mod tests {
    use super::moved;
    use prybar_mdl::ir::{Animation, ModelIr, Pose};

    #[test]
    fn a_lost_frame_and_a_destroyed_pose_count() {
        let pose = |x| Pose {
            position: [x, 0.0, 0.0],
            quat: [0.0, 0.0, 0.0, 1.0],
        };
        let model = |xs: &[f32]| ModelIr {
            animations: vec![Animation {
                frames: xs.iter().map(|x| vec![pose(*x)]).collect(),
                ..Animation::default()
            }],
            ..ModelIr::default()
        };
        let old = model(&[1.0, 2.0]);
        assert_eq!(moved(&old, &old), 0.0);
        assert_eq!(moved(&old, &model(&[1.0, 2.5])), 0.5);
        assert_eq!(moved(&old, &model(&[1.0])), f32::INFINITY);
        assert_eq!(moved(&old, &model(&[1.0, f32::NAN])), f32::INFINITY);
        let broken = model(&[f32::NAN]);
        assert_eq!(moved(&broken, &broken), 0.0);
    }
}
