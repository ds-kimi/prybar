use glam::Vec3;
use prybar_mdl::ir::{ConvexPiece, KvBlock, ModelIr, PhysSolid, Physics};

use super::to_bone;

/// One solid per bone, each in the space of its own when there are several,
/// held in place to the one above.
pub fn solids(ir: &ModelIr, mut phy: Physics, parts: Vec<(usize, Vec<ConvexPiece>)>) -> Physics {
    let at = phy.blocks.iter().position(|b| b.name == "solid");
    let like = at.map_or_else(KvBlock::default, |i| phy.blocks.remove(i));
    let bones: Vec<usize> = parts.iter().map(|p| p.0).collect();
    let mut new = blocks(ir, &like, &bones);
    new.append(&mut phy.blocks);
    phy.blocks = new;
    let several = parts.len() > 1;
    let solid = |(b, mut pieces): (usize, Vec<ConvexPiece>)| {
        let to = to_bone(ir, b);
        for p in &mut pieces {
            p.bone = b as i32;
            for v in p.triangles.iter_mut().flatten().filter(|_| several) {
                let at = to.rot * Vec3::from_array(*v).as_dvec3() + to.pos;
                *v = at.as_vec3().to_array();
            }
        }
        PhysSolid { pieces }
    };
    phy.solids = parts.into_iter().map(solid).collect();
    phy
}

/// What the text says of them: all like the one there was, no joint turns.
fn blocks(ir: &ModelIr, like: &KvBlock, bones: &[usize]) -> Vec<KvBlock> {
    let own = ["index", "name", "parent"];
    let kept = like.pairs.iter().filter(|p| !own.contains(&&*p.0));
    let solid = |(i, &b): (usize, &usize)| {
        let name = ir.bones[b].name.clone();
        let pairs = [("index", i.to_string()), ("name", name)];
        let pairs = pairs.map(|(k, v)| (k.to_owned(), v));
        KvBlock {
            name: "solid".into(),
            pairs: pairs.into_iter().chain(kept.clone().cloned()).collect(),
        }
    };
    let mut out: Vec<KvBlock> = bones.iter().enumerate().map(solid).collect();
    for (i, &b) in bones.iter().enumerate() {
        let Some(above) = above(ir, b, bones) else {
            continue;
        };
        let ends = [("parent", above), ("child", i)];
        let limits = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"].map(|k| (k, 0));
        let pairs = ends.into_iter().chain(limits);
        out.push(KvBlock {
            name: "ragdollconstraint".into(),
            pairs: pairs.map(|(k, v)| (k.to_owned(), v.to_string())).collect(),
        });
    }
    out
}

/// The solid of the nearest bone above `b` that has one.
fn above(ir: &ModelIr, b: usize, bones: &[usize]) -> Option<usize> {
    let up = |&b: &usize| usize::try_from(ir.bones.get(b)?.parent).ok();
    // As many steps as there are bones: a broken file can have a circle.
    let mut all = std::iter::successors(Some(b), up)
        .skip(1)
        .take(ir.bones.len());
    all.find_map(|u| bones.iter().position(|&o| o == u && o != b))
}
