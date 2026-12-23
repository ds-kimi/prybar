//! Edits that touch only a corner of what the other model has.

use prybar_mdl::ir::{Lod, LodMesh, Pose};
use prybar_testkit::models::living;

use crate::moving::{hung::hulls, merged, whole};

/// A new bone that moves is a change, though every old one stands still.
#[test]
fn a_new_bone_moves() {
    let mut ir = living();
    let mut tail = ir.bones[1].clone();
    (tail.name, tail.parent) = ("tail".into(), 1);
    ir.bones.push(tail);
    let rest = Pose {
        position: ir.bones[2].position,
        quat: ir.bones[2].quat,
    };
    for frame in ir.animations.iter_mut().flat_map(|a| &mut a.frames) {
        frame.push(rest);
    }
    ir.animations[0].frames[2][2].position[0] += 5.0;
    let back = merged(&whole(&ir), &living()).ir;
    let tail = |f: usize| back.animations[back.sequences[0].anims[0] as usize].frames[f][2];
    assert!((tail(2).position[0] - tail(0).position[0] - 5.0).abs() < 1e-3);
}

/// What only a lower LOD draws is not in a plain export.
#[test]
fn flexes_of_a_lower_lod_change_nothing() {
    let mut ir = living();
    let model = &mut ir.body_parts[0].models[0];
    let extra = model.vertices.len() as u32;
    let mut far = model.vertices[2].clone();
    far.position[0] += 50.0;
    model.vertices.push(far);
    let mesh = model.meshes.last_mut().unwrap();
    mesh.vertex_count += 1;
    let index = (extra as i32 - mesh.vertex_offset) as u16;
    let mut flex = ir.body_parts[0].models[0].meshes[0].flexes[0].clone();
    flex.deltas.truncate(1);
    flex.deltas[0].index = index;
    let model = &mut ir.body_parts[0].models[0];
    model.meshes.last_mut().unwrap().flexes.push(flex);
    let lod = LodMesh {
        triangles: vec![[0, 1, extra]],
    };
    let mut meshes = vec![LodMesh::default(); model.meshes.len()];
    *meshes.last_mut().unwrap() = lod;
    model.lods.truncate(1);
    model.lods.push(Lod {
        switch_point: 20.0,
        meshes,
    });
    let file = prybar_gltf::export(&ir, &Default::default()).into();
    let back = merged(&file, &ir);
    let flexes = &back.ir.body_parts[0].models[0].meshes[0].flexes;
    assert_eq!((flexes[0].desc, flexes[0].partner), (1, 2));
}

/// A box with two corners lowered has the same ends and triangles.
#[test]
fn a_ramp_in_the_same_box() {
    let mut ir = living();
    let pieces = &mut ir.physics.as_mut().unwrap().solids[0].pieces;
    for p in pieces[1].triangles.iter_mut().flatten() {
        if p[0] == 4.0 && p[2] == 20.0 {
            p[2] = 12.0;
        }
    }
    let back = merged(&whole(&ir), &living()).ir;
    assert_eq!(hulls(&ir), hulls(&back));
    assert_ne!(hulls(&living()), hulls(&back));
}

/// The one mesh with a face is it, whatever it is called now.
#[test]
fn a_renamed_face() {
    let mut ir = living();
    ir.body_parts[0].name = "face".into();
    ir.body_parts[0].models[0].name = "new".into();
    let back = merged(&whole(&ir), &living());
    let flexes = &back.ir.body_parts[0].models[0].meshes[0].flexes;
    assert!(flexes.iter().any(|f| f.partner == 2));
    let mut blank = whole(&ir);
    blank.json["meshes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .for_each(|m| {
            for p in m["primitives"].as_array_mut().unwrap() {
                p.as_object_mut().unwrap().remove("targets");
            }
        });
    let back = merged(&blank, &living());
    let lost = |w: &String| w.contains("eyes and shapes of \"body\" were left out");
    assert!(back.report.warnings.iter().any(lost), "{:?}", back.report);
}
