//! No input the parser can produce may panic the scene: indices past
//! every table, hostile parents, NaN everywhere.

mod geometry;
mod rig;

use proptest::prelude::*;
use prybar_mdl::ir::ModelIr;
use prybar_scene::{flex, mesh, pose};

fn float() -> impl Strategy<Value = f32> + Clone {
    prop_oneof![
        -10.0f32..10.0,
        Just(f32::NAN),
        Just(f32::INFINITY),
        Just(1e20),
        Just(0.0)
    ]
}

fn ir() -> impl Strategy<Value = ModelIr> {
    let parts = prop::collection::vec(geometry::part(), 0..3);
    let skins = prop::collection::vec(prop::collection::vec(any::<u16>(), 0..3), 0..3);
    (rig::rig(), parts, skins).prop_map(|(mut ir, body_parts, skins)| {
        (ir.body_parts, ir.skins) = (body_parts, skins);
        ir
    })
}

/// Every pose of every sequence, skinned onto the flexed scene.
fn exercise(ir: &ModelIr, scene: &mut mesh::Scene, t: f32, w: &[f32]) -> Result<(), TestCaseError> {
    let mut flexed = Vec::new();
    flex::apply(scene, ir, w, &mut flexed);
    prop_assert_eq!(flexed.len(), scene.vertices.len());
    scene.vertices = flexed;
    for seq in 0..=ir.sequences.len() {
        if let Some(locals) = pose::sample(ir, seq, t) {
            prop_assert_eq!(locals.len(), ir.bones.len());
        }
        if let Some(clip) = pose::Clip::new(ir, seq) {
            let world = clip.at(t);
            let mut out = Vec::new();
            pose::skin(scene, &clip.skinning(&world), &mut out);
            prop_assert_eq!(out.len(), scene.vertices.len());
            pose::joints(&world, &clip.parents);
        }
    }
    Ok(())
}

proptest! {
    #[test]
    fn arbitrary_ir_never_panics(
        ir in ir(),
        body in prop::collection::vec(0usize..4, 0..3),
        (skin, lod) in (0usize..4, 0usize..4),
        t in float(),
        w in prop::collection::vec(float(), 0..4),
    ) {
        let pick = mesh::Pick { body, skin, lod };
        if let Ok(mut scene) = mesh::build(&ir, &pick) {
            let verts = (scene.vertices.len() / mesh::STRIDE) as u32;
            prop_assert!(scene.indices.iter().all(|&i| i < verts));
            exercise(&ir, &mut scene, t, &w)?;
        }
    }
}
