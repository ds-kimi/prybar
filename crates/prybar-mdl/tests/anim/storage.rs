//! Where frames, IK rules and activity modifiers may sit in the file.

use super::fixture::{self, ints, put, ANIM, DATA};
use super::xs;
use prybar_mdl::parse;

/// An `.ani` can hold far more frames than its MDL has bytes; opening the
/// MDL alone must still list them.
#[test]
fn long_animation_in_a_missing_ani_keeps_its_metadata() {
    let mut mdl = fixture::build(true);
    ints(&mut mdl, &[(ANIM + 16, 1_000_000)]);
    let anim = &parse(&mdl).unwrap().animations[0];
    assert_eq!((anim.frame_count, anim.frames.len()), (1_000_000, 0));
}

#[test]
fn ik_rules_of_block_zero_follow_the_animdesc() {
    let mut mdl = fixture::build(false);
    let rel = (2000 - ANIM) as i32;
    ints(&mut mdl, &[(ANIM + 60, 1), (ANIM + 68, rel), (2004, 3)]);
    let rules = &parse(&mdl).unwrap().animations[0].ik_rules;
    assert_eq!(rules.iter().map(|r| r.kind).collect::<Vec<_>>(), [3]);
}

/// The engine never gets past a record for a bone the model lacks, so the
/// one behind it does not play: bone 0 stays in its bind pose.
#[test]
fn record_of_an_unknown_bone_ends_the_chain() {
    let mut mdl = fixture::build(false);
    put(&mut mdl, DATA, &[200, 0, 4, 0]);
    put(&mut mdl, DATA + 4, &fixture::stream());
    for x in xs(&parse(&mdl).unwrap()) {
        assert!((x + 2.0).abs() < 1e-5, "{x}");
    }
}

#[test]
fn v48_activity_modifiers_are_read() {
    let mut mdl = fixture::build(false);
    #[rustfmt::skip]
    ints(&mut mdl, &[
        (4, 48), (1200 + 184, 1200), (1200 + 188, 1), (2400, 3020 - 2400),
    ]);
    let ir = parse(&mdl).unwrap();
    assert_eq!(ir.sequences[0].activity_modifiers, ["walk"]);
}
