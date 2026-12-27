//! The texture's own sampling flags, as the engine and glTF use them.

use prybar_render::{render, Alpha};

use super::{fixtures, pixel, small};

const POINT_SAMPLE: u32 = 0x1;
const CLAMP_S: u32 = 0x4;
const CLAMP_T: u32 = 0x8;

/// The front of a cube whose every vertex reads `uv` of a 4x4 texture:
/// red in its first column, blue in the others.
fn front(flags: u32, uv: [f32; 2]) -> [u8; 4] {
    let mut ir = fixtures::cube();
    let vertices = &mut ir.body_parts[0].models[0].vertices;
    vertices.iter_mut().for_each(|v| v.uv = uv);
    let mut map = fixtures::Map::default();
    for m in 0..3 {
        fixtures::with(&mut map, m, [0, 0, 255, 255], Alpha::Opaque);
    }
    for file in map.files.values_mut() {
        file[20..24].copy_from_slice(&flags.to_le_bytes());
        for row in file[88..].chunks_mut(16) {
            row[..4].copy_from_slice(&[255, 0, 0, 255]);
        }
    }
    let out = render(&ir, &small(), &mut map).unwrap();
    pixel(&out.image, 32, 32)
}

#[test]
fn a_clamped_texture_does_not_wrap() {
    let [r, _, b, _] = front(0, [0.0, 0.5]);
    assert!(r > 50 && b > 50, "a tiled one mixes both edges: {r} {b}");
    let [r, _, b, _] = front(CLAMP_S, [0.0, 0.5]);
    assert!(r > 100 && b == 0, "{r} {b}");
    let [r, _, b, _] = front(CLAMP_S, [5.0, 0.5]);
    assert!(r == 0 && b > 100, "past the edge the last column: {r} {b}");
    let [r, _, b, _] = front(CLAMP_T, [0.0, 0.5]);
    assert!(r > 50 && b > 50, "the other axis still tiles: {r} {b}");
}

#[test]
fn a_point_sampled_texture_does_not_blend() {
    let [r, _, b, _] = front(POINT_SAMPLE, [0.24, 0.5]);
    assert!(r > 100 && b == 0, "{r} {b}");
    let [r, _, b, _] = front(POINT_SAMPLE | CLAMP_S, [1.0, 0.5]);
    assert!(r == 0 && b > 100, "{r} {b}");
}
