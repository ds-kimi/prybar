use prybar_mdl::ir::{ModelIr, Sequence};

/// Drops the animations only replaced sequences played. `before` are the
/// other model's sequences; an animation none of them played stays, as
/// its model has it for a reason.
pub fn drop(ir: &mut ModelIr, before: &[Sequence]) {
    let count = ir.animations.len();
    let played = |list: &[Sequence]| {
        let mut out = vec![false; count];
        let all = list.iter().flat_map(|s| &s.anims);
        for i in all.filter_map(|&a| usize::try_from(a).ok()) {
            if let Some(slot) = out.get_mut(i) {
                *slot = true;
            }
        }
        out
    };
    let (was, is) = (played(before), played(&ir.sequences));
    let mut new = Vec::with_capacity(count);
    let mut next = 0i16;
    for (was, is) in was.iter().zip(&is) {
        let kept = *is || !*was;
        new.push(if kept { next } else { -1 });
        next += i16::from(kept);
    }
    let mut each = new.iter();
    ir.animations
        .retain(|_| each.next().is_some_and(|&n| n >= 0));
    for a in ir.sequences.iter_mut().flat_map(|s| &mut s.anims) {
        let to = usize::try_from(*a).ok().and_then(|i| new.get(i));
        *a = to.copied().unwrap_or(-1);
    }
}
