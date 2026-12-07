use super::fixtures::{bone, bones, model};
use super::{include, Merged};
use crate::pose::sample;
use prybar_mdl::ir::ModelIr;

#[test]
fn moves_frames_by_bone_name_and_keeps_bind_for_the_rest() {
    let own = bones(&[("root", -1, 0.0), ("Hand", 0, 1.0), ("extra", 0, 2.0)]);
    let mut ir = model(own, &["ref"]);
    let other = bones(&[("root", -1, 0.0), ("other", 0, 0.0), ("hand", 0, 0.0)]);
    let inc = model(other, &["run", "walk"]);
    let want = Merged {
        sequences: 2,
        shadowed: 0,
        unmatched_bones: 1,
        truncated: 0,
    };
    assert_eq!(include(&mut ir, &inc), want);
    assert_eq!(ir.sequences.len(), 3);
    assert_eq!(ir.animations.len(), 2, "a shared animation is moved once");
    assert_eq!(ir.sequences[1].anims, vec![1]);
    assert_eq!(ir.sequences[2].bone_weights, vec![1.0, 1.0, 0.0]);
    let p = sample(&ir, 1, 0.0).expect("frames");
    assert_eq!(
        p[1].position,
        [0.0, 0.0, 5.0],
        "hand from the included frame"
    );
    assert_eq!(p[2].position, [0.0, 0.0, 2.0], "extra keeps its bind pose");
}

#[test]
fn the_models_own_sequence_wins_a_name_clash() {
    let mut ir = model(vec![bone("root", -1, 0.0)], &["Idle"]);
    let inc = model(vec![bone("root", -1, 0.0)], &["idle", "run"]);
    let m = include(&mut ir, &inc);
    assert_eq!((m.sequences, m.shadowed), (1, 1));
    assert_eq!(ir.sequences[0].anims, vec![0]);
    assert_eq!(ir.sequences[1].name, "run");
}

#[test]
fn nothing_is_added_without_a_shared_bone() {
    let mut ir = model(vec![bone("a", -1, 0.0)], &["ref"]);
    let inc = model(vec![bone("b", -1, 0.0)], &["run"]);
    assert_eq!(include(&mut ir, &inc).sequences, 0);
    assert_eq!(ir.sequences.len(), 1);
    let mut empty = ModelIr::default();
    assert_eq!(include(&mut empty, &inc), Merged::default());
}

#[test]
fn a_root_on_one_side_only_is_turned_in_or_out_of_animation_space() {
    // `hand` is a root in the included model: its stored frame is in
    // animation space, so the same pose as a child must come out turned.
    let mut ir = model(vec![bone("root", -1, 0.0), bone("hand", 0, 1.0)], &[]);
    let inc = model(vec![bone("hand", -1, 0.0)], &["run"]);
    include(&mut ir, &inc);
    let as_child = sample(&ir, 0, 0.0).expect("frames")[1];
    let alone = sample(&inc, 0, 0.0).expect("frames")[0];
    for k in 0..3 {
        assert!((as_child.position[k] - alone.position[k]).abs() < 1e-5);
    }
    // And back: a child in the included model that is a root here.
    let mut ir = model(vec![bone("hand", -1, 1.0)], &[]);
    let inc = model(vec![bone("root", -1, 0.0), bone("hand", 0, 0.0)], &["run"]);
    include(&mut ir, &inc);
    let p = sample(&ir, 0, 0.0).expect("frames")[0];
    assert!((p.position[2] - 5.0).abs() < 1e-5, "{p:?}");
}
