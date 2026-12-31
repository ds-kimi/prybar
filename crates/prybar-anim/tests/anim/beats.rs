//! What a clip does, read back.

use crate::check::{add, arms::arms};
use prybar_anim::beats::{beats, text, Beats};
use prybar_anim::{Clip, Known};

/// The gun waits, goes 2 units to the side and waits there.
fn read() -> Beats {
    let mut ir = arms();
    add(&mut ir, "move", |p, k| {
        let k = ((k - 0.3) / 0.4).clamp(0.0, 1.0);
        (0..4).for_each(|i| p[i].position[0] += 2.0 * k);
    });
    let known = Known::new(&ir);
    beats(&known, &Clip::of(&ir, 2).unwrap(), "move", &[])
}

#[test]
fn tells_moves_holds_and_grips() {
    let b = read();
    let s = text(&b);
    assert!(s.contains("f9-21  30-70%  moves 2 units"), "{s}");
    assert!(s.contains("f0-9  0-30%  holds"), "{s}");
    assert!(s.contains("gun held by Bip01 R Hand"), "{s}");
}
