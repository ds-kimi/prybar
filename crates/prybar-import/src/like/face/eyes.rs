use prybar_mdl::ir::{Eyeball, ModelIr, SubModel};

use crate::like::Bones;
use crate::report::ImportReport;

/// The eyeballs of `from` on the file's bones and materials.
pub fn moved(
    from: &SubModel,
    (ir, like): (&ModelIr, &ModelIr),
    bones: &Bones,
    report: &mut ImportReport,
) -> Vec<Eyeball> {
    let one = |eye: &Eyeball| {
        let texture = material(like, eye.texture).and_then(|name| slot(ir, name));
        if texture.is_none() {
            let name = &eye.name;
            report.warn(format!(
                "Eyeball {name:?} was left out: no mesh has its material"
            ));
        }
        Some(Eyeball {
            bone: bones.own(eye.bone)?,
            texture: texture?,
            ..eye.clone()
        })
    };
    from.eyeballs.iter().filter_map(one).collect()
}

/// The skin 0 material of slot `slot`.
fn material(ir: &ModelIr, slot: i32) -> Option<&str> {
    let slot = usize::try_from(slot).ok()?;
    let worn = ir.skins.first().and_then(|row| row.get(slot));
    let index = worn.map_or(slot, |&m| usize::from(m));
    ir.materials.get(index).map(|m| m.name.as_str())
}

fn slot(ir: &ModelIr, name: &str) -> Option<i32> {
    let slots = ir.skins.first().map_or(ir.materials.len(), Vec::len);
    let slots = 0..i32::try_from(slots).ok()?;
    let same = |s: &i32| material(ir, *s).is_some_and(|m| m.eq_ignore_ascii_case(name));
    slots.into_iter().find(same)
}
