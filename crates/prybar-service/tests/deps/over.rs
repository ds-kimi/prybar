//! The override folder (`with`) wins over the model's tree in deps,
//! render and export.

use super::over_tree::setup;
use prybar_service::deps::{deps, DepOrigin, DepsOptions};
use prybar_service::model::{export, render, ExportOptions, RenderOptions};

/// Red and green totals over the drawn (non-transparent) pixels.
fn red_green(png: &[u8]) -> (u64, u64) {
    let img = image::load_from_memory(png).unwrap().into_rgba8();
    let drawn = img.pixels().filter(|p| p[3] > 0);
    drawn.fold((0, 0), |(r, g), p| {
        (r + u64::from(p[0]), g + u64::from(p[1]))
    })
}

#[test]
fn deps_list_override_files() {
    let (tmp, arg, over) = setup();
    let mut opts = DepsOptions {
        game_dirs: Some(Vec::new()),
        with: Some(over.clone()),
        ..Default::default()
    };
    let r = deps(std::slice::from_ref(&arg), &opts).unwrap();
    let tex = r
        .files
        .iter()
        .find(|d| d.path == "materials/models/test/wood.vtf");
    assert_eq!(tex.unwrap().origin, DepOrigin::Override);
    assert_eq!(r.searched[0], over.display().to_string());
    opts.with = Some(tmp.path().join("typo"));
    let err = deps(&[arg], &opts).unwrap_err();
    assert_eq!(err.exit_code(), prybar_service::ExitCode::NotFound);
}

#[test]
fn render_draws_the_override() {
    let (_tmp, arg, over) = setup();
    let mut ro = RenderOptions {
        size: 64,
        ..Default::default()
    };
    let (r, g) = red_green(&render(&arg, &ro).unwrap().png);
    assert!(g > r * 4, "without override the model is green: {r} {g}");
    ro.with = Some(over);
    let (r, g) = red_green(&render(&arg, &ro).unwrap().png);
    assert!(r > g * 4, "the override texture is drawn: {r} {g}");
}

#[test]
fn export_embeds_the_override() {
    let (tmp, arg, over) = setup();
    let eo = ExportOptions {
        out: tmp.path().join("out"),
        with: Some(over),
        ..Default::default()
    };
    let rep = export(&[arg], &eo, &|_| {}).unwrap();
    let glb = std::fs::read(&rep.models[0].file).unwrap();
    let at = glb
        .windows(8)
        .position(|w| w == b"\x89PNG\r\n\x1a\n")
        .unwrap();
    let (r, g) = red_green(&glb[at..]);
    assert!(r > g * 4, "the glb embeds the override texture: {r} {g}");
}
