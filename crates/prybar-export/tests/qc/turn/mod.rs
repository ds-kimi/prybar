//! What studiomdl turns as it compiles is written turned back.

mod row;

use super::fixture;
use prybar_export::qc::{decompile_files, QcOptions};
use prybar_mdl::ir::{ConvexPiece, PhysSolid, Physics, Vertex};
use prybar_mdl::ModelIr;

/// One triangle, as mesh and as collision, and an attachment.
fn prop(flags: i32) -> ModelIr {
    let mut ir = fixture::ir();
    ir.flags = flags;
    ir.version = 48;
    (ir.illum_position, ir.eye_position) = ([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]);
    (ir.hull_min, ir.hull_max) = ([-1.0, -2.0, -3.0], [4.0, 5.0, 6.0]);
    (ir.view_min, ir.view_max) = ([-7.0, -8.0, -9.0], [7.0, 8.0, 9.0]);
    let hat = &mut ir.body_parts[1].models[0];
    let place = |p| Vertex {
        position: p,
        normal: [1.0, 0.0, 0.0],
        ..Vertex::default()
    };
    let corners = [[1.0, 2.0, 3.0], [5.0, 2.0, 3.0], [1.0, 2.0, 9.0]];
    hat.vertices = corners.map(place).to_vec();
    hat.lods[0].meshes = vec![Default::default()];
    hat.lods[0].meshes[0].triangles = vec![[0, 1, 2]];
    let pieces = vec![ConvexPiece {
        bone: 0,
        triangles: vec![corners],
    }];
    ir.physics = Some(Physics {
        solids: vec![PhysSolid { pieces }],
        ..Physics::default()
    });
    ir
}

/// The QC, the mesh and the collision.
fn written(ir: &ModelIr) -> [String; 3] {
    let files = decompile_files(ir, QcOptions::default());
    [".qc", "hat.smd", "_physics.smd"].map(|end| {
        let file = files.iter().find(|f| f.name.ends_with(end));
        file.unwrap_or_else(|| panic!("no {end}")).text.clone()
    })
}

#[test]
fn a_static_prop_is_turned_back_and_a_plain_model_is_not() {
    let [qc, mesh, solid] = written(&prop(0x10));
    let turned = "  0 2.000000 -1.000000 3.000000 0.000000 -1.000000 0.000000";
    assert!(mesh.contains(turned), "{mesh}");
    assert!(solid.contains("  0 2.000000 -1.000000 3.000000"), "{solid}");
    assert!(
        qc.contains(r#""eyes" "head" 2 -1 3 rotate 0 -90 0"#),
        "{qc}"
    );

    let [qc, mesh, solid] = written(&prop(0));
    let kept = "  0 1.000000 2.000000 3.000000 1.000000 0.000000 0.000000";
    assert!(mesh.contains(kept), "{mesh}");
    assert!(solid.contains("  0 1.000000 2.000000 3.000000"), "{solid}");
    assert!(qc.contains(r#""eyes" "head" 1 2 3 rotate 0 0 0"#), "{qc}");
}

#[test]
fn points_are_turned_back_and_boxes_never() {
    for flags in [0, 0x10] {
        let [qc, ..] = written(&prop(flags));
        for line in [
            "$illumposition 2 -1 3",
            "$eyeposition 5 -4 6",
            "$bbox -1 -2 -3 4 5 6",
            "$cbox -7 -8 -9 7 8 9",
        ] {
            assert!(qc.contains(line), "{line}: {qc}");
        }
    }
}
