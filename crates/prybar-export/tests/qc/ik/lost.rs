use super::rules::{rule, ruled, WHOLE};

/// Offsets cannot tell where a hand is; hostile indices name nothing.
#[test]
fn rules_that_cannot_be_rebuilt_are_not_options() {
    let text = ruled(0x4, vec![rule(1, 0, WHOLE)]);
    assert!(text.contains("  //  ikrule \"rhand\" touch"), "{text}");
    let mut lost = rule(1, 0, WHOLE);
    lost.bone = 999;
    let text = ruled(
        0,
        vec![
            rule(1, -1, WHOLE),
            rule(3, 99, WHOLE),
            rule(2, 0, WHOLE),
            lost,
        ],
    );
    assert!(!text.contains("ikrule"), "{text}");
}
