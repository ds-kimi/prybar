use super::{prop, written};

#[test]
fn a_long_row_of_animations_stays_one() {
    let mut ir = prop(0);
    ir.sequences.truncate(1);
    let seq = &mut ir.sequences[0];
    (seq.anims, seq.group_size) = (vec![0; 9], [9, 1]);
    assert!(written(&ir)[0].contains("  blendwidth 9\n"));
    let seq = &mut ir.sequences[0];
    (seq.anims, seq.group_size) = (vec![0; 3], [3, 1]);
    assert!(!written(&ir)[0].contains("blendwidth"));
}
