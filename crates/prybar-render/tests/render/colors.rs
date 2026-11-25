//! Colors land where the camera convention puts them; missing
//! materials show the checker.

use prybar_render::{render, Background, MaterialStatus, NoTextures, Options};

use super::{fixtures, pixel, small};

#[test]
fn yaw_zero_looks_at_the_front_and_180_at_the_back() {
    let ir = fixtures::cube();
    let front = render(&ir, &small(), &mut fixtures::cube_textures()).unwrap();
    let [r, g, b, a] = pixel(&front.image, 32, 32);
    assert!(r > 100 && g == 0 && b == 0 && a == 255, "{r} {g} {b} {a}");
    let back = Options {
        yaw: 180.0,
        ..small()
    };
    let back = render(&ir, &back, &mut fixtures::cube_textures()).unwrap();
    let [r, g, b, _] = pixel(&back.image, 32, 32);
    assert!(b > 100 && r == 0 && g == 0, "{r} {g} {b}");
    assert!(front.report.missing.is_empty(), "{:?}", front.report);
    let found = front
        .report
        .materials
        .iter()
        .all(|m| m.status == MaterialStatus::Found);
    assert!(found && front.report.materials.len() == 3);
    assert_eq!(
        front.report.materials[0].texture.as_deref(),
        Some("materials/models/t0.vtf")
    );
}

#[test]
fn missing_materials_are_drawn_as_the_checker_and_listed() {
    let mut map = fixtures::cube_textures();
    map.mats.remove(&0);
    map.files.remove("models/t1");
    let opts = Options {
        size: 256,
        ..small()
    };
    let out = render(&fixtures::cube(), &opts, &mut map).unwrap();
    let px: Vec<&[u8]> = out.image.rgba.chunks(4).collect();
    assert!(px.contains(&&[255, 0, 255, 255][..]) && px.contains(&&[0, 0, 0, 255][..]));
    assert_eq!(out.report.missing, ["front", "back"]);
    let status: Vec<_> = out.report.materials.iter().map(|m| m.status).collect();
    use MaterialStatus::*;
    assert_eq!(status, [MissingMaterial, MissingTexture, Found]);
    let note = |text: &str| out.report.notes.iter().any(|n| n.contains(text));
    assert!(note("Material front not found; drawn as a checker"));
    assert!(note(
        "Texture materials/models/t1.vtf: not found; drawn as a checker"
    ));
}

#[test]
fn background_is_transparent_or_the_given_color() {
    let ir = fixtures::cube();
    let clear = render(&ir, &small(), &mut NoTextures).unwrap();
    assert_eq!(pixel(&clear.image, 0, 0), [0; 4]);
    let solid = Options {
        background: Background::Solid([10, 20, 30, 255]),
        ..small()
    };
    let solid = render(&ir, &solid, &mut NoTextures).unwrap();
    assert_eq!(pixel(&solid.image, 0, 0), [10, 20, 30, 255]);
}

/// A vertex far past any real model is left out of the framing and of
/// the drawing, instead of streaking its triangle across the picture.
#[test]
fn a_far_away_vertex_is_left_out() {
    let mut ir = fixtures::cube();
    let clean = render(&ir, &small(), &mut fixtures::cube_textures()).unwrap();
    let sub = &mut ir.body_parts[0].models[0];
    let mut far = sub.vertices[0].clone();
    far.position = [5e7, 0.0, 0.0];
    sub.vertices.push(far);
    let n = sub.vertices.len() as u32 - 1;
    sub.lods[0].meshes[0].triangles.push([0, 1, n]);
    let out = render(&ir, &small(), &mut fixtures::cube_textures()).unwrap();
    assert!(out.image == clean.image);
}
