//! Files that would take hours to draw.

use prybar_render::{render, NoTextures};

use super::{fixtures, small};

/// The same large triangles listed over and over fill the picture for
/// hours; that is an error, not a hang.
#[test]
fn endless_overdraw_is_refused() {
    let mut ir = fixtures::cube();
    let tris = &mut ir.body_parts[0].models[0].lods[0].meshes[0].triangles;
    *tris = tris.repeat(10_000);
    let got = render(&ir, &small(), &mut NoTextures).unwrap_err();
    assert!(got.contains("times over"), "{got}");
}
