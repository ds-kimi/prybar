use prybar_mdl::ir::{Animation, IkRule, ModelIr};
use prybar_testkit::models::living;

use super::super::{merged, whole};

fn rule(kind: i32, bone: i32) -> IkRule {
    IkRule {
        kind,
        bone,
        influence: [0.0, 0.0, 1.0, 1.0],
        ..IkRule::default()
    }
}

/// `living` whose `swing` holds a hand on a bone.
fn holding() -> ModelIr {
    let mut ir = living();
    ir.animations[0].ik_rules = vec![rule(1, 1)];
    ir
}

fn of<'a>(ir: &'a ModelIr, sequence: &str) -> &'a Animation {
    let seq = ir.sequences.iter().find(|s| s.name == sequence).unwrap();
    &ir.animations[seq.anims[0] as usize]
}

/// Without its rules the QC would say `noautoik`, and the hand slides.
#[test]
fn ik_rules_come_back_from_the_other_model() {
    let mut ir = holding();
    let mut file = whole(&ir);
    let swing = ir.sequences[0].name.clone();
    let back = merged(&file, &ir).ir;
    assert_eq!(of(&back, &swing).ik_rules, [rule(1, 1)]);
    // Now the file differs from the model it is read with.
    ir.animations[0].frames[0][1].position[1] += 5.0;
    let back = merged(&file, &ir).ir;
    assert_eq!(of(&back, &swing).ik_rules, [rule(1, 1)]);
    // A new one is left to studiomdl, which releases each chain.
    file.json["animations"][0]["name"] = "fresh".into();
    crate::support::strip_extras(&mut file);
    let back = merged(&file, &ir).ir;
    let fresh = &of(&back, "fresh").ik_rules;
    assert_eq!(fresh.iter().map(|r| r.kind).collect::<Vec<_>>(), [4]);
    let qc = prybar_export::qc::decompile_files(&back, Default::default());
    let qc = &qc.last().unwrap().text;
    let (_, after) = qc.split_once("a_swing\" {").unwrap_or(("", qc));
    assert!(after.contains("touch"), "{qc}");
}
