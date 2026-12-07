//! Which meshes draw which material, through every skin family.

use super::User;
use prybar_mdl::ModelIr;

/// Skin family rows as material indices. A model without a table has
/// one family that draws each slot's own material; a row shorter than
/// a slot draws the slot's own material, as the engine does.
pub fn families(ir: &ModelIr) -> Vec<Vec<usize>> {
    let slots = ir.skins.iter().map(Vec::len).max().unwrap_or(0);
    if slots == 0 {
        return vec![(0..ir.materials.len()).collect()];
    }
    let row = |r: &Vec<u16>| {
        (0..slots)
            .map(|s| r.get(s).map_or(s, |&m| usize::from(m)))
            .collect()
    };
    ir.skins.iter().map(row).collect()
}

/// `users[material]`: every LOD 0 mesh drawing it in some family.
pub fn users(ir: &ModelIr, families: &[Vec<usize>]) -> Vec<Vec<User>> {
    let mut out = vec![Vec::new(); ir.materials.len()];
    for part in &ir.body_parts {
        for model in &part.models {
            for (mesh, m) in model.meshes.iter().enumerate() {
                let slot = m.material.max(0) as usize;
                let user = User {
                    bodygroup: part.name.clone(),
                    choice: model.name.clone(),
                    mesh,
                    slot,
                };
                add(&mut out, families, user);
            }
        }
    }
    out
}

/// Adds `user` under every material its slot maps to, once each.
fn add(out: &mut [Vec<User>], families: &[Vec<usize>], user: User) {
    for row in families {
        let material = row.get(user.slot).copied().unwrap_or(user.slot);
        if let Some(list) = out.get_mut(material) {
            if !list.contains(&user) {
                list.push(user.clone());
            }
        }
    }
}
