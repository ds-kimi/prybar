use prybar_export::smd::placed_solids;
use prybar_mdl::ir::{ConvexPiece, KvBlock, ModelIr, PhysSolid, Physics};
use prybar_testkit::models::cube;

use super::things::{cupboard, BODY, DOOR};
use super::with;

const LEAF: &str = r#"[{"name": "door", "take": [{"pieces": [2, 3]}], "edge": ["-x", "y"]}]"#;

fn solid(boxes: &[[[f32; 3]; 2]]) -> ModelIr {
    let mut ir = cupboard();
    let pair = |k: &str, v: &str| (k.to_owned(), v.to_owned());
    ir.physics = Some(Physics {
        solids: vec![PhysSolid {
            pieces: boxes
                .iter()
                .map(|b| ConvexPiece {
                    bone: 0,
                    triangles: cube(b[0], b[1]),
                })
                .collect(),
        }],
        blocks: vec![KvBlock {
            name: "solid".into(),
            pairs: vec![
                pair("index", "0"),
                pair("name", "root"),
                pair("damping", "0.7"),
            ],
        }],
        ..Physics::default()
    });
    ir
}

/// Each part on its own bone, and where it was.
#[test]
fn the_collision_of_the_door_goes_with_it() {
    let mut ir = solid(&[BODY, DOOR]);
    let before = placed_solids(&ir);
    with(&mut ir, LEAF).unwrap();
    let after = placed_solids(&ir);
    assert_eq!((after.len(), after[0].bone, after[1].bone), (2, 0, 1));
    for (was, is) in before[0].pieces.iter().zip([&after[0], &after[1]]) {
        let (was, is) = (was.iter().flatten().flatten(), is.pieces[0].iter());
        for (a, b) in was.zip(is.flatten().flatten()) {
            assert!((a - b).abs() < 1e-3, "{a} {b}");
        }
    }
    let phy = ir.physics.unwrap();
    assert_eq!(
        (phy.blocks[1].get("name"), phy.blocks[1].get("damping")),
        (Some("door"), Some("0.7"))
    );
    assert_eq!(
        (phy.blocks[2].get("parent"), phy.blocks[2].get("child")),
        (Some("0"), Some("1"))
    );
}

#[test]
fn one_hull_around_it_all_stays() {
    let mut ir = solid(&[[[-20.0, -6.0, 0.0], [20.0, 30.0, 60.0]]]);
    let before = ir.physics.clone();
    let made = with(&mut ir, LEAF).unwrap();
    assert_eq!(ir.physics, before);
    let told = |w: &String| w.contains("stays on root") && w.contains("door");
    assert!(made.warnings.iter().any(told), "{:?}", made.warnings);
}

/// All of it on one new bone is no ragdoll.
#[test]
fn a_part_alone_stays_one_solid() {
    let mut ir = solid(&[DOOR]);
    with(&mut ir, LEAF).unwrap();
    let after = placed_solids(&ir);
    assert_eq!((after.len(), after[0].bone), (1, 1));
    assert_eq!(after[0].pieces[0], cube(DOOR[0], DOOR[1]));
}
