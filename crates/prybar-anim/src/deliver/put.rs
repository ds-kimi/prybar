use prybar_mdl::ir::{Animation, ModelIr};
use prybar_scene::pose;

use super::LOOPING;
use crate::{Baked, Error, MAX_ANIMATIONS};

/// Stores the frames and returns their number: in place of what sequence
/// `old` played when nothing else plays it, so it does not stay unused.
pub fn animation(
    ir: &mut ModelIr,
    old: Option<usize>,
    baked: &Baked,
    name: &str,
) -> Result<i16, Error> {
    let before = old.and_then(|i| pose::animation(ir, i)).cloned();
    let store = |f: &Vec<_>| pose::store(&ir.bones, f, None);
    let anim = Animation {
        name: name.into(),
        fps: baked.fps as f32,
        flags: if baked.looping { LOOPING } else { 0 },
        frame_count: baked.frames.len(),
        frames: baked.frames.iter().map(store).collect(),
        // They are timed by parts of its length, like events.
        ik_rules: before.map(|b| b.ik_rules).unwrap_or_default(),
        ..Animation::default()
    };
    if let Some(a) = old.and_then(|i| own(ir, i)) {
        ir.animations[a] = anim;
        return Ok(a as i16);
    }
    let full = || Error::Model("The model has too many animations for another one".into());
    let at = Some(ir.animations.len()).filter(|n| *n < MAX_ANIMATIONS);
    let at = at.ok_or_else(full)?;
    ir.animations.push(anim);
    Ok(at as i16)
}

/// The animation of sequence `i` when it is its only one and no other
/// sequence plays it.
fn own(ir: &ModelIr, i: usize) -> Option<usize> {
    let [a] = ir.sequences[i].anims[..] else {
        return None;
    };
    let plays = ir.sequences.iter().filter(|s| s.anims.contains(&a));
    let once = plays.count() == 1;
    usize::try_from(a)
        .ok()
        .filter(|&a| once && a < ir.animations.len())
}
