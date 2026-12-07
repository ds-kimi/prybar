//! The skin flow on a real (synthetic) model file: extract, paint,
//! apply, then render and deps through the built folder.

mod compare;
#[path = "../deps/over_tree.rs"]
mod over_tree;
mod real;
#[allow(dead_code)]
#[path = "../deps/tree.rs"]
mod tree;

use prybar_service::deps::{deps, DepOrigin, DepsOptions};
use prybar_service::model::{render, RenderOptions};
use prybar_service::skin::{apply, extract, ApplyOptions, ExtractOptions, SkinOptions};
use std::path::{Path, PathBuf};

/// Red and green totals over the drawn pixels.
fn red_green(png: &[u8]) -> (u64, u64) {
    let img = image::load_from_memory(png).unwrap().into_rgba8();
    let drawn = img.pixels().filter(|p| p[3] > 0);
    drawn.fold((0, 0), |(r, g), p| {
        (r + u64::from(p[0]), g + u64::from(p[1]))
    })
}

/// Extracts `arg` into `tmp/work`, paints its first PNG red, applies
/// into `tmp/built`; returns the built folder.
fn painted(arg: &str, tmp: &Path) -> PathBuf {
    let (work, out) = (tmp.join("work"), tmp.join("built"));
    let source = SkinOptions {
        game_dirs: Some(Vec::new()),
    };
    let o = ExtractOptions {
        source,
        ..Default::default()
    };
    let png = extract(arg, &work, &o).unwrap().files[0].file.clone();
    let mut img = image::open(&png).unwrap().into_rgba8();
    img.pixels_mut().for_each(|p| (p[0], p[1]) = (255, 0));
    img.save(&png).unwrap();
    let built = apply(&work, &out, &ApplyOptions::default()).unwrap();
    assert_eq!(built.built[0].path, "materials/models/test/wood.vtf");
    out
}

#[test]
fn paint_apply_and_preview() {
    let (tmp, arg, _) = over_tree::setup();
    let out = painted(&arg, tmp.path());
    let ro = RenderOptions {
        size: 64,
        with: Some(out.clone()),
        ..Default::default()
    };
    let (red, green) = red_green(&render(&arg, &ro).unwrap().png);
    assert!(
        red > green * 4,
        "the painted texture is drawn: {red} {green}"
    );
    let opts = DepsOptions {
        game_dirs: Some(Vec::new()),
        with: Some(out),
        ..Default::default()
    };
    let d = deps(&[arg], &opts).unwrap();
    let tex = d
        .files
        .iter()
        .find(|f| f.path == "materials/models/test/wood.vtf");
    assert_eq!(tex.map(|t| t.origin), Some(DepOrigin::Override));
}
