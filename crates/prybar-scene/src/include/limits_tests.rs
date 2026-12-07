//! Delta offsets across a root change, and the `i16` animation cap.

use super::fixtures::{bone, model};
use super::include;
use crate::pose::sample;
use prybar_mdl::ir::{Animation, Pose};

/// `STUDIO_DELTA` on both the sequence and the animation.
const DELTA: i32 = 0x0004;

#[test]
fn a_delta_offset_on_a_root_changing_bone_plays_the_same() {
    let s = std::f32::consts::FRAC_1_SQRT_2;
    let d = Pose {
        position: [1.0, 2.0, 3.0],
        quat: [s, 0.0, 0.0, s],
    };
    for post in [false, true] {
        let flags = DELTA | if post { 0x0010 } else { 0 };
        let mut inc = model(vec![bone("hand", -1, 0.0)], &["wave"]);
        (inc.animations[0].frames, inc.animations[0].flags) = (vec![vec![d]], flags);
        inc.sequences[0].flags = flags;
        let mut ir = model(vec![bone("root", -1, 0.0), bone("hand", 0, 0.0)], &[]);
        include(&mut ir, &inc);
        let got = sample(&ir, 0, 0.0).expect("frames")[1];
        let want = sample(&inc, 0, 0.0).expect("frames")[0];
        let close = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5);
        assert!(
            close(&got.position, &want.position),
            "post {post}: {got:?} {want:?}"
        );
        assert!(
            close(&got.quat, &want.quat),
            "post {post}: {got:?} {want:?}"
        );
    }
}

#[test]
fn sequences_past_the_animation_index_cap_are_counted_not_half_added() {
    let mut ir = model(vec![bone("root", -1, 0.0)], &[]);
    ir.animations = vec![Animation::default(); i16::MAX as usize];
    let inc = model(vec![bone("root", -1, 0.0)], &["a", "b", "c"]);
    let m = include(&mut ir, &inc);
    // "a" takes the last index; "b" and "c" share animation 0 of the
    // include, already moved, so they still fit.
    assert_eq!((m.sequences, m.truncated), (3, 0));
    let mut inc = inc;
    inc.animations.push(Animation::default());
    inc.sequences[2].anims = vec![1];
    inc.sequences[2].name = "d".into();
    let m = include(&mut ir, &inc);
    assert_eq!((m.sequences, m.shadowed, m.truncated), (0, 2, 1));
    assert_eq!(ir.animations.len(), i16::MAX as usize + 1);
}

#[test]
fn a_blend_grid_starting_on_a_bad_index_plays_its_first_valid_cell() {
    let mut ir = model(vec![bone("root", -1, 0.0)], &[]);
    let mut inc = model(vec![bone("root", -1, 0.0)], &["run"]);
    inc.sequences[0].anims = vec![99, 0, 0];
    assert_eq!(include(&mut ir, &inc).sequences, 1);
    // The fixture model already holds one animation of its own.
    assert_eq!(ir.sequences[0].anims, vec![1, 1, 1]);
    inc.sequences[0].anims = vec![-1];
    let mut ir = model(vec![bone("root", -1, 0.0)], &[]);
    include(&mut ir, &inc);
    assert_eq!(
        (ir.sequences[0].anims.as_slice(), ir.animations.len()),
        (&[-1i16][..], 1)
    );
}
