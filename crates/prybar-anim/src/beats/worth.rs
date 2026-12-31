use crate::known::loose;
use crate::rig::Role;
use crate::Known;

/// Bones to look at and what to see them from: loose parts on the one that
/// leads them, hands, feet, hips and head in the model, hinges and slides on
/// what carries them, and all others that are no part of a body.
pub(super) fn worth(k: &Known) -> Vec<(usize, Option<usize>)> {
    let mut out: Vec<(usize, Option<usize>)> = Vec::new();
    for l in loose(k) {
        out.push((l.head, None));
        out.extend(l.parts.iter().map(|&p| (p, Some(l.head))));
    }
    for role in [Role::Hand, Role::Foot, Role::Pelvis, Role::Head] {
        out.extend(k.with_role(role).into_iter().map(|i| (i, None)));
    }
    for m in &k.rig.moves {
        let on = m.on.as_ref().and_then(|o| k.bone(o));
        let body = |i: &usize| k.rig.bones[*i].role.is_some();
        out.extend(k.bone(&m.bone).filter(|i| !body(i)).map(|i| (i, on)));
    }
    let others = k.parents.iter().copied().enumerate();
    out.extend(others.filter(|(i, _)| k.rig.bones[*i].role.is_none()));
    let mut seen = std::collections::HashSet::new();
    out.retain(|b| seen.insert(b.0));
    out
}
