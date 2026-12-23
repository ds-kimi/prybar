use prybar_mdl::ir::{Bone, ConvexPiece, KvBlock, PhysSolid, Physics};

use super::pieces::Triangle;

/// Kilograms, about a chair: what a collision mesh gets when nothing
/// says how heavy it is.
pub const DEFAULT_MASS: f32 = 10.0;

/// One solid of `pieces` for the whole model (`$collisionmodel`).
pub fn model(pieces: Vec<Vec<Triangle>>, bones: &[Bone], mass: f32) -> Physics {
    let pair = |k: &str, v: String| (k.to_owned(), v);
    let name = bones.first().map_or(String::new(), |b| b.name.clone());
    let solid = KvBlock {
        name: "solid".into(),
        pairs: vec![pair("index", "0".into()), pair("name", name)],
    };
    let concave = i32::from(pieces.len() > 1).to_string();
    let edit = KvBlock {
        name: "editparams".into(),
        pairs: vec![
            pair("totalmass", mass.to_string()),
            pair("concave", concave),
        ],
    };
    let piece = |triangles| ConvexPiece { bone: 0, triangles };
    Physics {
        solids: vec![PhysSolid {
            pieces: pieces.into_iter().map(piece).collect(),
        }],
        blocks: vec![solid, edit],
        ..Physics::default()
    }
}
