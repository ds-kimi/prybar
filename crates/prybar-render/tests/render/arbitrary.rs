//! Hostile geometry and options never panic.

use proptest::prelude::*;
use prybar_mdl::ir::Vertex;
use prybar_render::{render, NoTextures, Options};

use super::fixtures;

fn float() -> impl Strategy<Value = f32> + Clone {
    prop_oneof![
        -50.0f32..50.0,
        Just(f32::NAN),
        Just(f32::INFINITY),
        Just(1e20),
        Just(0.0)
    ]
}

fn vertex() -> impl Strategy<Value = Vertex> {
    let f = float();
    (
        prop::array::uniform3(f.clone()),
        prop::array::uniform3(f.clone()),
        prop::array::uniform2(f),
    )
        .prop_map(|(position, normal, uv)| Vertex {
            position,
            normal,
            uv,
            weights: vec![(0, 1.0)],
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]
    #[test]
    fn arbitrary_models_never_panic(
        vertices in prop::collection::vec(vertex(), 0..12),
        tris in prop::collection::vec(prop::array::uniform3(0u32..14), 0..12),
        yaw in float(),
        pitch in float(),
        grid in 0u32..5,
        sequence in prop::option::of(0usize..2),
        frame in float(),
    ) {
        let ir = fixtures::model(vertices, vec![tris], &["m"]);
        let opts = Options { size: 32, yaw, pitch, grid, sequence, frame, ..Options::default() };
        if let Ok(out) = render(&ir, &opts, &mut NoTextures) {
            prop_assert_eq!(out.image.rgba.len() as u32, out.image.width * out.image.height * 4);
        }
        let mut slide = fixtures::sliding_cube();
        slide.animations[0].frames[1][0].quat = [pitch, yaw, frame, f32::NAN];
        let _ = render(&slide, &Options { size: 32, sequence: Some(0), frame: 0.5, ..Options::default() }, &mut NoTextures);
    }
}

/// Huge texture coordinates on a missing material: the checker's cell
/// math saturates instead of overflowing.
#[test]
fn huge_uvs_draw_the_checker() {
    let mut ir = fixtures::cube();
    for v in &mut ir.body_parts[0].models[0].vertices {
        v.uv = [1e19, -1e19];
    }
    let out = render(
        &ir,
        &Options {
            size: 32,
            ..Options::default()
        },
        &mut NoTextures,
    )
    .unwrap();
    assert!(out.report.views[0].drawn > 0);
}
