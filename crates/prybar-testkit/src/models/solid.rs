// limits: allow lines -- plain literals, clearer whole
use prybar_mdl::ir::{ConvexPiece, KvBlock, PhysSolid, Physics, Vec3};

/// Two boxes that share a face, one solid of `mass` kilograms.
pub fn boxes(mass: f32) -> Physics {
    let block = |name: &str, pairs: &[(&str, String)]| KvBlock {
        name: name.into(),
        pairs: pairs
            .iter()
            .map(|(k, v)| ((*k).into(), v.clone()))
            .collect(),
    };
    let piece = |min, max| ConvexPiece {
        bone: 0,
        triangles: cube(min, max),
    };
    Physics {
        solids: vec![PhysSolid {
            pieces: vec![
                piece([0.0; 3], [4.0, 2.0, 10.0]),
                piece([0.0, 0.0, 10.0], [4.0, 2.0, 20.0]),
            ],
        }],
        blocks: vec![
            block(
                "solid",
                &[
                    ("index", "0".into()),
                    ("name", "root".into()),
                    ("damping", "0.7".into()),
                ],
            ),
            block(
                "editparams",
                &[("totalmass", mass.to_string()), ("concave", "1".into())],
            ),
        ],
        ..Physics::default()
    }
}

/// The twelve triangles of a box, facing out.
pub fn cube(min: Vec3, max: Vec3) -> Vec<[Vec3; 3]> {
    let corner = |i: usize| [0, 1, 2].map(|c| if i >> c & 1 == 0 { min[c] } else { max[c] });
    let sides = [
        [0, 4, 6, 2],
        [1, 3, 7, 5],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 2, 3, 1],
        [4, 5, 7, 6],
    ];
    let halves = sides
        .iter()
        .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]]);
    halves.map(|t| t.map(corner)).collect()
}
