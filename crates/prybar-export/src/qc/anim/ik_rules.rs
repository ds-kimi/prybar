use crate::qc::fmt::{num, quote};
use prybar_mdl::ir::{Animation, IkRule};
use prybar_mdl::ModelIr;
use std::collections::HashSet;
use std::fmt::Write;

const STUDIO_DELTA: i32 = 0x4;
const RELEASE: i32 = 4;
/// What studiomdl stores for a rule without a `range`.
const WHOLE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// The `ikrule` options of an animation: hands that stay on a weapon, feet
/// that stay on the ground. studiomdl releases every chain no rule names,
/// so plain releases are left to it, and `noautoik` says when the original
/// had none.
pub fn write(s: &mut String, ir: &ModelIr, anim: &Animation) {
    // A set: a crafted file can have more than a search per chain could take.
    let chains = anim.ik_rules.iter().map(|r| usize::try_from(r.chain).ok());
    let named: HashSet<_> = chains.collect();
    let auto = (0..ir.ik_chains.len()).all(|c| named.contains(&Some(c)));
    // Otherwise nothing is left to studiomdl, plain releases included.
    if !auto {
        s.push_str("  noautoik\n");
    }
    for rule in &anim.ik_rules {
        if !auto || rule.kind != RELEASE || rule.influence != WHOLE {
            line(s, ir, anim, rule);
        }
    }
}

/// studiomdl works out where the end of the chain is from the frames. Those
/// of a delta animation are offsets, which would give a wrong place, so its
/// rule is only told of.
fn line(s: &mut String, ir: &ModelIr, anim: &Animation, rule: &IkRule) {
    let chain = usize::try_from(rule.chain).ok();
    let Some(chain) = chain.and_then(|c| ir.ik_chains.get(c)) else {
        return;
    };
    let Some(kind) = kind(ir, rule) else {
        return;
    };
    let placed = matches!(rule.kind, 1 | 3 | 5);
    if placed && anim.flags & STUDIO_DELTA != 0 {
        s.push_str("  // needs the frames before subtract:\n  //");
    }
    let _ = write!(s, "  ikrule {} {kind}", quote(&chain.name));
    if rule.slot != rule.chain {
        let _ = write!(s, " target {}", rule.slot);
    }
    if placed && rule.kind != 1 {
        let (height, floor) = (num(rule.height), num(rule.floor));
        let _ = write!(
            s,
            " height {height} pad {} floor {floor}",
            num(rule.radius * 2.0)
        );
    }
    range(s, anim, rule);
    s.push('\n');
}

/// `STUDIO_IK_*`; 2 (world) has no option.
fn kind(ir: &ModelIr, rule: &IkRule) -> Option<String> {
    let bone = usize::try_from(rule.bone)
        .ok()
        .and_then(|b| ir.bones.get(b));
    match rule.kind {
        1 => bone.map(|b| format!("touch {}", quote(&b.name))),
        3 => Some("footstep".to_owned()),
        RELEASE => Some("release".to_owned()),
        5 => Some(format!("attachment {}", quote(&rule.attachment))),
        6 => Some("unlatch".to_owned()),
        _ => None,
    }
}

/// Stored as cycles, read as frames.
fn range(s: &mut String, anim: &Animation, rule: &IkRule) {
    let last = anim.frame_count.saturating_sub(1) as f32;
    let peak = rule.contact == rule.influence[1];
    if last == 0.0 || (rule.influence == WHOLE && peak) {
        return;
    }
    let frame = |cycle: f32| num((cycle * last).round());
    let _ = write!(s, " range {}", rule.influence.map(frame).join(" "));
    if !peak {
        let _ = write!(s, " contact {}", frame(rule.contact));
    }
}
