//! A small Lua example that plays a new sequence in Garry's Mod, chosen by
//! what the sequence is for.

mod fill;
mod safe;
mod write;

#[cfg(test)]
mod tests;

use prybar_mdl::ir::{ModelIr, Sequence};

pub use write::write;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Weapon,
    Gesture,
    Entity,
}

impl Kind {
    pub fn folder(self) -> &'static str {
        match self {
            Kind::Weapon => "weapons",
            Kind::Gesture => "autorun",
            Kind::Entity => "entities",
        }
    }
}

/// A view model by its activity or its name, a player model by its spine and
/// its place, else an entity.
pub fn kind(ir: &ModelIr, seq: &Sequence) -> Kind {
    let name = ir.name.to_ascii_lowercase().replace('\\', "/");
    let file = name.rsplit('/').next().unwrap_or(&name);
    let act = seq.activity_name.as_str();
    if act.starts_with("ACT_VM_") || file.starts_with("v_") || name.starts_with("weapons/c_") {
        return Kind::Weapon;
    }
    let spine = |b: &prybar_mdl::ir::Bone| b.name.eq_ignore_ascii_case("ValveBiped.Bip01_Spine");
    let player = format!("/{name}").contains("/player/") || act.starts_with("ACT_GMOD_");
    if player && ir.bones.iter().any(spine) {
        return Kind::Gesture;
    }
    Kind::Entity
}
