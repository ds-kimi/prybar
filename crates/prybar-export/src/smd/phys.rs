use super::phys_piece;
use super::phys_space::{solid_pose, Space};
use super::skeleton;
use crate::facing;
use prybar_mdl::ir::{KvBlock, PhysSolid, Physics, Vec3};
use prybar_mdl::ModelIr;
use std::collections::HashMap;

/// One solid of the collision model in model space.
pub struct PlacedSolid {
    /// The bone that carries it.
    pub bone: usize,
    /// Convex pieces, each a list of triangles.
    pub pieces: Vec<Vec<[Vec3; 3]>>,
}

/// Collision SMD from the loaded `.phy`, `None` without one.
pub fn physics_smd(ir: &ModelIr) -> Option<String> {
    ir.physics.as_ref()?;
    let mut s = String::from("version 1\n");
    skeleton::write(&mut s, &ir.bones);
    s.push_str("triangles\n");
    let facing = facing::of_mesh(ir);
    for solid in placed_solids(ir) {
        for tris in &solid.pieces {
            let tris: Vec<_> = tris.iter().map(|t| t.map(facing)).collect();
            phys_piece::write(&mut s, solid.bone, &tris);
        }
    }
    s.push_str("end\n");
    Some(s)
}

/// The solids of the loaded `.phy`; empty without one. A single
/// solid is stored in model space; ragdoll solids are each stored in the
/// space of their bone and moved back to the bind pose here, unless the
/// solid carries its own reference pose (VTMB `origin`/`angles`).
pub fn placed_solids(ir: &ModelIr) -> Vec<PlacedSolid> {
    let Some(phy) = &ir.physics else {
        return Vec::new();
    };
    let ragdoll = phy.solids.len() > 1;
    let blocks = solid_blocks(phy);
    let place = |(si, solid): (usize, &PhysSolid)| {
        let block = blocks.get(&si).copied();
        let bone = solid_bone(ir, phy, block.and_then(|b| b.get("name")), si);
        let bind = ir.bones.get(bone).map(|b| b.pose_to_bone);
        // Only VTMB writes `origin`/`angles` with this meaning.
        let pose = block.filter(|_| ir.version == 2531).and_then(solid_pose);
        let to_model = Space::pick(pose, bind.filter(|_| ragdoll));
        let place = |t: &[Vec3; 3]| t.map(|v| to_model.apply(v));
        let pieces = solid.pieces.iter();
        PlacedSolid {
            bone,
            pieces: pieces
                .map(|p| p.triangles.iter().map(place).collect())
                .collect(),
        }
    };
    phy.solids.iter().enumerate().map(place).collect()
}

/// Solid index to text block from the text section, built once so the
/// lookup stays linear on files with many solids and blocks.
fn solid_blocks(phy: &Physics) -> HashMap<usize, &KvBlock> {
    let solids = phy.blocks.iter().filter(|b| b.name == "solid");
    solids
        .filter_map(|b| Some((b.get("index")?.parse().ok()?, b)))
        .collect()
}

/// The ledge client data is a fallback for files whose names do not
/// match a bone (renamed bones).
fn solid_bone(ir: &ModelIr, phy: &Physics, name: Option<&str>, solid: usize) -> usize {
    let by_name = name.and_then(|n| ir.bones.iter().position(|b| b.name.eq_ignore_ascii_case(n)));
    let by_client = phy.solids[solid]
        .pieces
        .first()
        .and_then(|p| usize::try_from(p.bone).ok())
        .filter(|&b| b < ir.bones.len());
    by_name.or(by_client).unwrap_or(0)
}
