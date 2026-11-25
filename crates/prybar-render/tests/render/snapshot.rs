//! Reference images of synthetic models, compared with a small
//! tolerance so float differences between machines do not fail them.
//! `PRYBAR_BLESS=1 cargo test -p prybar-render` rewrites them; look at
//! the new files before committing.

use std::path::PathBuf;

use prybar_mdl::ir::ModelIr;
use prybar_render::{render, Alpha, Background, Image, NoTextures, Options, Textures};

use super::fixtures;

/// Renders and compares with `snapshots/<name>.png`: every channel
/// within 3 levels, except up to 0.5% of the pixels (edges, where one
/// float rounding flips coverage).
fn shot(name: &str, ir: &ModelIr, opts: &Options, src: &mut dyn Textures) {
    let img = render(ir, opts, src).unwrap().image;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("tests/render/snapshots/{name}.png"));
    if std::env::var_os("PRYBAR_BLESS").is_some() {
        std::fs::write(&path, img.png().unwrap()).unwrap();
        return;
    }
    let want = decode(&path, name);
    assert_eq!((want.width, want.height), (img.width, img.height), "{name}");
    let pairs = want.rgba.chunks(4).zip(img.rgba.chunks(4));
    let off = pairs
        .filter(|(a, b)| a.iter().zip(*b).any(|(x, y)| x.abs_diff(*y) > 3))
        .count();
    let total = (img.width * img.height) as usize;
    assert!(off * 200 <= total, "{name}: {off} of {total} pixels differ");
}

fn decode(path: &std::path::Path, name: &str) -> Image {
    let file = std::fs::read(path)
        .unwrap_or_else(|_| panic!("{name}.png missing; run with PRYBAR_BLESS=1"));
    let mut reader = png::Decoder::new(std::io::Cursor::new(file))
        .read_info()
        .unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    Image {
        width: info.width,
        height: info.height,
        rgba,
    }
}

fn at(size: u32) -> Options {
    Options {
        size,
        ..Options::default()
    }
}

#[test]
fn renders_match_the_reference_images() {
    let cube = fixtures::cube();
    shot("cube", &cube, &at(128), &mut fixtures::cube_textures());
    shot("cube_missing", &cube, &at(128), &mut NoTextures);
    let posed = Options {
        sequence: Some(0),
        frame: 0.5,
        yaw: -60.0,
        pitch: 40.0,
        ..at(128)
    };
    shot(
        "cube_posed",
        &fixtures::sliding_cube(),
        &posed,
        &mut fixtures::cube_textures(),
    );
    let mut glass = fixtures::cube_textures();
    fixtures::with(&mut glass, 2, [40, 200, 90, 110], Alpha::Blend);
    shot("cube_glass", &cube, &at(128), &mut glass);
    let grid = Options {
        grid: 4,
        background: Background::Solid([40, 40, 48, 255]),
        ..at(256)
    };
    let mut map = fixtures::Map::default();
    fixtures::with(&mut map, 0, [180, 120, 60, 255], Alpha::Opaque);
    shot("sphere_grid", &fixtures::sphere(12, 16), &grid, &mut map);
}
