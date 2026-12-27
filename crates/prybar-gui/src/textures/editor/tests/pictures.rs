//! Which picture is on screen after a switch, and when its memory goes.

use std::sync::Arc;

use gpui::TestAppContext;

use super::{image, open, write};

/// A closed texture leaves the GPU: each one is up to 64 MB there.
#[gpui::test]
fn closing_a_texture_frees_its_picture(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let png = write(
        dir.path(),
        "a.png",
        image(16, 16, false),
        &Default::default(),
    );
    let (view, mut cx) = open(cx, &png);
    let shown = view.read_with(&cx, |v, _| v.shown.as_ref().unwrap().image.clone());
    cx.update(|w, _| w.refresh());
    cx.run_until_parked();
    assert!(cx.update(|w, _| w.has_image_atlas_entry(&shown)), "painted");
    view.update(&mut cx, |v, cx| v.show(None, cx));
    cx.run_until_parked();
    assert!(!cx.update(|w, _| w.has_image_atlas_entry(&shown)), "freed");
}

/// A slot without a texture never gets the picture of the one before it,
/// however late that lands.
#[gpui::test]
fn a_late_decode_is_not_shown_for_another_slot(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let sample = crate::sample::write(dir.path()).unwrap();
    let (view, mut cx) = open(cx, &sample.model);
    assert!(view.read_with(&cx, |v, _| v.shown.is_some()));
    view.update(&mut cx, |v, cx| {
        v.select(0, cx);
        v.select(7, cx);
    });
    cx.run_until_parked();
    assert!(view.read_with(&cx, |v, _| v.shown.is_none()));
}

#[gpui::test]
fn a_failed_decode_leaves_no_old_picture(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let sample = crate::sample::write(dir.path()).unwrap();
    let (view, mut cx) = open(cx, &sample.model);
    let vtf = dir.path().join("src/materials/models/test/box.vtf");
    std::fs::write(vtf, b"VTF\0cut short").unwrap();
    view.update(&mut cx, |v, cx| v.select(0, cx));
    cx.run_until_parked();
    let (problem, shown) = view.read_with(&cx, |v, _| (v.problem.clone(), v.shown.is_some()));
    assert!(problem.is_some() && !shown, "{problem:?}");
}

/// A model compiled again to the same path is looked up again.
#[test]
fn a_rewritten_model_gets_a_new_set() {
    let dir = tempfile::tempdir().unwrap();
    let sample = crate::sample::write(dir.path()).unwrap();
    let load = || {
        let ir = prybar_service::model::open(&sample.model.to_string_lossy()).unwrap();
        let ir = Arc::new(ir);
        let set = crate::textures::load(&sample.model.clone().into(), ir.clone());
        Arc::ptr_eq(&set.ir, &ir)
    };
    load();
    let mut bytes = std::fs::read(&sample.model).unwrap();
    bytes.push(0);
    std::fs::write(&sample.model, bytes).unwrap();
    assert!(load(), "the textures are of the model before");
}
