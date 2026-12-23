//! What of the other model must still hold after an edit.

use prybar_mdl::ir::{Flex, ModelIr};
use prybar_testkit::models::living;

use crate::moving::{hung::hulls, merged, whole};
use crate::support::File;

/// A lone solid needs no bone; a ragdoll without its bones gives way to
/// the file's own mesh.
#[test]
fn collision_of_other_bones() {
    let back = merged(&File::triangle(), &living()).ir;
    assert_eq!(hulls(&back), hulls(&living()));
    let mut ragdoll = living();
    let phy = ragdoll.physics.as_mut().unwrap();
    phy.solids.push(phy.solids[0].clone());
    let mut second = phy.blocks[0].clone();
    second.pairs = vec![("index".into(), "1".into()), ("name".into(), "arm".into())];
    phy.blocks.insert(1, second);
    let mut file = living();
    file.bones[0].name = "x".into();
    file.bones[1].name = "y".into();
    let back = merged(&whole(&file), &ragdoll);
    assert_eq!(hulls(&back.ir), hulls(&file));
}

/// VTMB poses each solid itself, which the import must have applied.
#[test]
fn vtmb_solids_stay_in_place() {
    let mut like = living();
    like.version = 2531;
    let solid = &mut like.physics.as_mut().unwrap().blocks[0];
    solid.pairs.push(("origin".into(), "1 2 3".into()));
    solid.pairs.push(("angles".into(), "0 90 0".into()));
    let placed = |ir: &ModelIr| prybar_export::smd::placed_solids(ir)[0].pieces.clone();
    let mut file = whole(&living());
    file.json["nodes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .for_each(|n| {
            if n["name"] == "collision" {
                n["name"] = "attachment:x".into();
                n.as_object_mut().unwrap().remove("mesh");
            }
        });
    let back = merged(&file, &like).ir;
    assert_eq!(placed(&back), placed(&like));
    assert_ne!(placed(&back), placed(&living()));
}

/// The box a model is culled by grows with it.
#[test]
fn boxes_follow_the_mesh() {
    let mut like = living();
    (like.hull_min, like.hull_max) = ([-9.0; 3], [9.0; 3]);
    let mut ir = like.clone();
    let quad = &mut ir.body_parts[0].models[0].vertices;
    let top = (0..quad.len()).max_by(|a, b| {
        let z = |i: &usize| quad[*i].position[2];
        z(a).total_cmp(&z(b))
    });
    quad[top.unwrap()].position[2] += 100.0;
    let back = merged(&whole(&ir), &like).ir;
    assert!(
        (back.hull_max[2] - 109.0).abs() < 1e-2,
        "{:?}",
        back.hull_max
    );
    assert_eq!((back.hull_min, back.view_max), ([-9.0; 3], like.view_max));
    assert_eq!(merged(&whole(&like), &like).ir.hull_max, [9.0; 3]);
}

/// A new shape called like an old slider gets another one.
#[test]
fn a_new_shape_named_like_a_slider() {
    let mut ir = living();
    ir.flex_descs.push("smile".into());
    let mesh = &mut ir.body_parts[0].models[0].meshes[0];
    let new = Flex {
        desc: 4,
        ..mesh.flexes[1].clone()
    };
    mesh.flexes.push(new);
    let back = merged(&whole(&ir), &living()).ir;
    let names: Vec<_> = back.flex_controllers.iter().map(|c| &*c.name).collect();
    assert_eq!(names, ["smile", "frown", "smile_2"]);
}
