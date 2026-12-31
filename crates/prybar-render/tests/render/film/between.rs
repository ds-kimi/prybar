use super::{lift, shoot, strip};
use crate::small;

/// A swing that is back at each cell looks still: the strip says so, and
/// says nothing when its cells show the way.
#[test]
fn a_swing_between_the_cells_is_told() {
    let mut ir = lift();
    let frames = &mut ir.animations[0].frames;
    for (i, f) in frames.iter_mut().enumerate() {
        f[0].position[2] = if i % 2 == 0 { 0.0 } else { 40.0 };
    }
    let told = |n| {
        let r = shoot(&ir, &strip(n), &small()).unwrap().render.report;
        r.notes
            .into_iter()
            .find(|n| n.starts_with("Between the cells"))
    };
    let note = told(6).expect("a note");
    assert!(note.contains("`root` goes 40.0 units"), "{note}");
    assert_eq!(told(11), None);
}
