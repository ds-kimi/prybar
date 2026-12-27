use prybar_mdl::ir::FlexOp;
use prybar_mdl::ModelIr;
use std::collections::BTreeSet;

/// Old models keep descs that nothing uses (`player/group01/male_07` has
/// two); a fresh studiomdl run has no line to make them from.
pub fn flexes(ir: &ModelIr) -> usize {
    let mut used = BTreeSet::new();
    for rule in &ir.flex_rules {
        used.insert(rule.flex);
        used.extend(rule.ops.iter().filter_map(|op| match op {
            FlexOp::FetchFlex(d) => Some(*d),
            _ => None,
        }));
    }
    for model in ir.body_parts.iter().flat_map(|b| &b.models) {
        let shapes = model.meshes.iter().flat_map(|m| &m.flexes);
        used.extend(
            shapes
                .flat_map(|f| [Some(f.desc), Some(f.partner).filter(|p| *p > 0)])
                .flatten(),
        );
        for eye in &model.eyeballs {
            used.extend(eye.upper_flex_descs.iter().chain(&eye.lower_flex_descs));
            used.extend([eye.upper_lid_flex_desc, eye.lower_lid_flex_desc]);
        }
    }
    let known = |d: &&i32| usize::try_from(**d).is_ok_and(|d| d < ir.flex_descs.len());
    used.iter().filter(known).count()
}
