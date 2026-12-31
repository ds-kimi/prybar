// limits: allow fns -- one helper that reads a clip and what each says of it
//! What a clip does, read back.

use crate::check::{add, arms::arms};
use prybar_anim::beats::{beats, text, Beats};
use prybar_anim::{Clip, Known};
use prybar_mdl::ir::Pose;

/// A new sequence of the arms, read.
fn read(to: impl Fn(&mut Vec<Pose>, f32)) -> Beats {
    let mut ir = arms();
    add(&mut ir, "move", to);
    let known = Known::new(&ir);
    beats(&known, &Clip::of(&ir, 2).unwrap(), "move", &[])
}

/// The gun waits, goes 2 units to the side and waits there.
#[test]
fn tells_moves_holds_and_grips() {
    let b = read(|p, k| {
        let k = ((k - 0.3) / 0.4).clamp(0.0, 1.0);
        (0..4).for_each(|i| p[i].position[0] += 2.0 * k);
    });
    let s = text(&b);
    assert!(s.contains("f9-21  30-70%  moves 2 units"), "{s}");
    assert!(s.contains("f0-9  0-30%  holds"), "{s}");
    assert!(s.contains("gun held by Bip01 R Hand"), "{s}");
    assert_eq!(b.pauses.len(), 1, "{s}");
    assert_eq!(b.pauses[0].frames, [0, 9]);
    // Within a quarter of a unit counts as there.
    assert_eq!(b.settle.unwrap().frames, [20, 30]);
}

#[test]
fn slow_is_no_pause_and_still_is_one() {
    let slow = read(|p, k| (0..4).for_each(|i| p[i].position[0] += 2.0 * k));
    assert_eq!(slow.pauses, [], "{}", text(&slow));
    let still = read(|_, _| ());
    assert_eq!(still.pauses[0].frames, [0, 30]);
    assert!(still.parts.is_empty() && still.settle.is_none());
}

/// One speed all the way, and a start that is faster than the end.
#[test]
fn tells_how_the_speed_goes() {
    let pace = |way: fn(f32) -> f32| {
        let b = read(|p, k| (0..4).for_each(|i| p[i].position[0] += way(k)));
        let all = b.parts[0].beats.iter().filter_map(|b| b.pace?.shape);
        all.map(|p| (p.fastest, p.even)).collect::<Vec<_>>()
    };
    assert_eq!(pace(|k| k)[0].1, 1.0);
    let (fastest, even) = pace(|k| 1.0 - (1.0 - k) * (1.0 - k))[0];
    assert!(fastest < 0.1 && even < 0.4, "{fastest} {even}");
}

/// Nothing else moves, so the finger is what it is about.
#[test]
fn a_finger_alone_is_told() {
    let b = read(|p, k| p[4].position[2] += k);
    assert_eq!(b.parts[0].bone, "Bip01 R Finger1");
}

/// 602 frames are read in steps of two, which miss the last one.
#[test]
fn the_last_frame_of_a_long_clip_counts() {
    let mut ir = arms();
    add(&mut ir, "long", |p, k| {
        let far = if k < 1.0 { 0.0 } else { 9.0 };
        (0..4).for_each(|i| p[i].position[0] += far);
    });
    let frames = &mut ir.animations[2].frames;
    let first = frames[0].clone();
    frames.splice(0..0, vec![first; 571]);
    let known = Known::new(&ir);
    let b = beats(&known, &Clip::of(&ir, 2).unwrap(), "long", &[]);
    let end = b.parts[0].beats.last().unwrap();
    assert_eq!((b.frames, end.span.frames[1], b.returns), (602, 601, false));
    // 9 units in the one frame between the last two, not in two.
    let speed = end.pace.unwrap().units_per_second;
    assert!((speed - 270.0).abs() < 1.0, "{speed}");
}
