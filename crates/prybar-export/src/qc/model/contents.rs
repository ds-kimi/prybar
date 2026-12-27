use prybar_mdl::ModelIr;
use std::fmt::Write;

/// `CONTENTS_*` bits `$contents` has a word for.
const NAMES: [(i32, &str); 4] = [
    (0x1, "solid"),
    (0x8, "grate"),
    (0x0200_0000, "monster"),
    (0x2000_0000, "ladder"),
];

/// `$contents`, which every bone gets: a `grate` lets bullets or sight
/// through. Solid is the default and is not written, nor is a value with
/// bits no word stands for, or bones that do not agree.
pub fn model(s: &mut String, ir: &ModelIr) {
    let Some(contents) = ir.bones.first().map(|b| b.contents) else {
        return;
    };
    let known: i32 = NAMES.iter().map(|(bit, _)| bit).sum();
    let same = ir.bones.iter().all(|b| b.contents == contents);
    if !same || matches!(contents, 0 | 1) || contents & !known != 0 {
        return;
    }
    s.push_str("$contents");
    for (_, name) in NAMES.iter().filter(|(bit, _)| contents & bit != 0) {
        let _ = write!(s, " \"{name}\"");
    }
    s.push('\n');
}
