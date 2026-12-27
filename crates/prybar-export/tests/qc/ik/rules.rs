use super::{qc, with_chains};
use prybar_mdl::ir::IkRule;

/// The QC of an animation of 11 frames with these rules.
pub fn ruled(flags: i32, rules: Vec<IkRule>) -> String {
    let mut ir = with_chains();
    ir.ik_chains[1].name = "lfoot".into();
    ir.animations[0].flags = flags;
    ir.animations[0].ik_rules = rules;
    qc(&ir)
}

pub fn rule(kind: i32, chain: i32, influence: [f32; 4]) -> IkRule {
    IkRule {
        kind,
        chain,
        slot: chain,
        bone: 1,
        influence,
        contact: influence[1],
        ..IkRule::default()
    }
}

pub const WHOLE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// Hands on a weapon and feet on the ground, as GMod's studiomdl read
/// them back.
#[test]
fn rules_are_written_with_the_animation() {
    let step = IkRule {
        height: 18.0,
        radius: 2.5,
        contact: 0.6,
        slot: 3,
        ..rule(3, 1, [0.1, 0.5, 1.0, 1.2])
    };
    let text = ruled(0, vec![rule(1, 0, WHOLE), step]);
    let touch = "  ikrule \"rhand\" touch \"head\"\n";
    let step =
        "  ikrule \"lfoot\" footstep target 3 height 18 pad 5 floor 0 range 1 5 10 12 contact 6\n";
    assert!(text.contains(&format!("{touch}{step}}}\n")), "{text}");
    assert!(!text.contains("noautoik"));
}

/// studiomdl adds a plain release for each chain without a rule.
#[test]
fn plain_releases_are_left_to_studiomdl() {
    let text = ruled(0, vec![rule(4, 0, WHOLE), rule(4, 1, [0.0, 0.1, 0.5, 1.0])]);
    assert_eq!(text.matches("ikrule").count(), 1);
    assert!(text.contains("  ikrule \"lfoot\" release range 0 1 5 10\n"));
    assert!(ruled(0, Vec::new()).contains("  noautoik\n"));
}
