use glam::{DMat4, DVec3};

use super::agree::{choose, near};

const NONE: DMat4 = DMat4::IDENTITY;

/// What `choose` makes of `n` joints when `pose` moves joint `i`.
fn placed(likely: [DMat4; 2], n: usize, pose: impl Fn(usize) -> DMat4) -> DMat4 {
    let at = |i: usize| DMat4::from_translation(DVec3::X * i as f64);
    let binding: Vec<_> = (0..n).map(|i| Some(at(i))).collect();
    let posed: Vec<_> = (0..n).map(|i| pose(i) * at(i)).collect();
    choose(likely, &binding, &posed)
}

fn bend(i: usize) -> DMat4 {
    DMat4::from_rotation_z((i + 1) as f64 * 0.04)
}

/// A transform baked into the matrices of a file at rest: all joints
/// agree on it. Once some are posed that is no longer known, and the
/// armature or the scene is used.
#[test]
fn only_all_joints_together_overrule_the_file() {
    let baked = DMat4::from_scale(DVec3::splat(2.0)) * DMat4::from_translation(DVec3::X * 500.0);
    for n in [2, 41, 129] {
        assert!(near(&placed([NONE; 2], n, |_| baked), &baked), "{n} joints");
        let some = placed([NONE; 2], n, |i| if i == 0 { bend(i) } else { baked });
        assert_eq!(some, NONE, "{n} joints");
    }
    // Every joint posed under a scaled armature, as Blender writes it:
    // only the size tells the scene is right.
    let small = DMat4::from_scale(DVec3::splat(0.0254));
    assert_eq!(placed([small, NONE], 17, bend), NONE);
    assert_eq!(placed([NONE, small], 17, bend), NONE);
}

/// In a posed skeleton, neither a hand that moves as one, a scaled prop
/// bone, a lone joint, a raised arm nor joints under a scaled one decide
/// for the whole model. Then the same with the scene standing in for an
/// armature off in size, or confirmed by a single joint.
#[test]
fn small_groups_do_not_win() {
    let size = |s: f64| DMat4::from_scale(DVec3::splat(s));
    let armature = [NONE; 2];
    let scene = [size(0.01), NONE];
    let moved = [DMat4::from_translation(DVec3::X * 100.0), NONE];
    let rest = |on: bool, i: usize| if on { NONE } else { bend(i) };
    type Pose<'a> = &'a dyn Fn(usize) -> DMat4;
    let cases: [([DMat4; 2], usize, Pose<'_>); 8] = [
        (armature, 64, &|i| bend(if i == 38 { 37 } else { i })),
        (armature, 64, &|i| if i == 37 { size(0.5) } else { bend(i) }),
        (armature, 1, &bend),
        (armature, 4, &|i| rest(i == 0, i.min(2))),
        (armature, 100, &|i| {
            rest(i < 40, i) * size(if i < 40 { 1.0 } else { 1.5 })
        }),
        (scene, 64, &|i| rest(i == 9, i)),
        (scene, 64, &|i| {
            rest(i < 3, if (20..35).contains(&i) { 20 } else { i })
        }),
        (moved, 1, &|_| NONE),
    ];
    for (at, (likely, n, pose)) in cases.into_iter().enumerate() {
        assert_eq!(placed(likely, n, pose), NONE, "case {at}");
    }
}
