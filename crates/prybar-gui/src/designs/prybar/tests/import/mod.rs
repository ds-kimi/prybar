//! The Import screen through simulated clicks: a real project from a
//! glTF file, a compiled model in 3D, and what went wrong.

mod steps;
mod wait;

use gpui::TestAppContext;

use super::{forms, window};
use crate::state::{AppState, Screen, ToastKind};
use steps::{click, folder, glb, open, type_in};
use wait::{for_real, settle};

/// A dropped file fills the field; Import writes the project and the
/// report shows, with nothing in 3D as nothing was compiled.
#[gpui::test]
fn a_gltf_becomes_a_project(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx, false);
    cx.executor().allow_parking();
    let dir = tempfile::tempdir().expect("tempdir");
    let file = glb(dir.path());
    open(&mut cx, file.clone());
    assert_eq!(state.read_with(&cx, |s, _| s.screen), Screen::Import);
    let f = forms(&mut cx).import;
    let typed = f
        .input
        .read_with(&cx, |i, _| i.text() == file.to_string_lossy());
    assert!(typed, "the field has the dropped file");
    type_in(
        &mut cx,
        &f.out,
        &dir.path().join("out").display().to_string(),
    );
    for_real(&mut cx, &state);
    click(&mut cx, "pb-imp-run");
    settle(&mut cx, &state);
    assert_eq!(state.read_with(&cx, |s, _| s.import.error.clone()), None);
    for id in ["pb-imp-items", "pb-imp-model-0", "pb-imp-result"] {
        assert!(cx.debug_bounds(id).is_some(), "{id} drawn");
    }
    assert!(cx.debug_bounds("pb-imp-3d").is_none());
    let wrote = |s: &AppState| s.import.report.as_ref().map(|r| r.models[0].qc.is_file());
    assert_eq!(state.read_with(&cx, |s, _| wrote(s)), Some(true));
}

/// The compiled model shows in the docked view, which loads it again
/// after another import; full size keeps showing it.
#[gpui::test]
fn a_compiled_model_shows_in_3d(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx, false);
    let dir = folder(&mut cx, &["a.glb", "bad.glb"]);
    open(&mut cx, dir.join("a.glb"));
    click(&mut cx, "pb-imp-compile");
    click(&mut cx, "pb-game-1");
    let view = forms(&mut cx).viewport;
    for run in 1..=2 {
        click(&mut cx, "pb-imp-run");
        settle(&mut cx, &state);
        assert!(cx.debug_bounds("pb-imp-3d").is_some());
        let shown = state.read_with(&cx, |s, _| s.imported_shown());
        assert_eq!(shown.map(|s| s.run), Some(run));
        assert!(view.read_with(&cx, |v, _| v.triangles) > 0);
    }
    view.update(&mut cx, |_, cx| cx.emit(crate::viewport::view::Full));
    cx.run_until_parked();
    assert_eq!(state.read_with(&cx, |s, _| s.screen), Screen::ModelPreview);
    assert!(cx.debug_bounds("pb-no-model").is_none());
    view.update(&mut cx, |_, cx| cx.emit(crate::viewport::view::Full));
    cx.run_until_parked();
    assert_eq!(state.read_with(&cx, |s, _| s.screen), Screen::Import);
}

/// A bad file is named with its reason; an import that cannot run says
/// why and leaves no item behind.
#[gpui::test]
fn failures_are_told(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx, true);
    let dir = folder(&mut cx, &["bad.glb"]);
    open(&mut cx, dir.join("bad.glb"));
    click(&mut cx, "pb-imp-run");
    settle(&mut cx, &state);
    assert!(cx.debug_bounds("pb-imp-failed").is_some());
    let toast = state.read_with(&cx, |s, _| s.toasts.last().map(|t| t.kind));
    assert_eq!(toast, Some(ToastKind::Error));
    state.update(&mut cx, |s, _| {
        s.tools.backend.import = |_, _, _, _| Err("no Wine was found".into())
    });
    click(&mut cx, "pb-imp-run");
    settle(&mut cx, &state);
    assert!(cx.debug_bounds("pb-imp-error").is_some());
    assert!(cx.debug_bounds("pb-imp-items").is_none());
}

/// Nothing runs without a file or with a bad field; the folded options
/// open, and what is typed there reaches the import.
#[gpui::test]
fn options_reach_the_import(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx, false);
    let dir = folder(&mut cx, &["a.glb"]);
    state.update(&mut cx, |s, cx| s.navigate(Screen::Import, cx));
    cx.run_until_parked();
    click(&mut cx, "pb-imp-run");
    let runs = |cx: &gpui::VisualTestContext| state.read_with(cx, |s, _| s.import.runs);
    assert_eq!(runs(&cx), 0, "nothing to import");
    let f = forms(&mut cx).import;
    type_in(&mut cx, &f.input, &dir.display().to_string());
    assert!(cx.debug_bounds("pb-imp-over").is_none(), "folded");
    click(&mut cx, "pb-imp-more");
    click(&mut cx, "pb-imp-over");
    click(&mut cx, "pb-imp-zup");
    type_in(&mut cx, &f.fps, "0");
    click(&mut cx, "pb-imp-run");
    assert_eq!(runs(&cx), 0, "0 frames per second");
    click(&mut cx, "pb-imp-more");
    assert!(cx.debug_bounds("pb-imp-fps").is_some(), "the error stays");
    type_in(&mut cx, &f.fps, "24");
    type_in(&mut cx, &f.name, "props/b.mdl");
    click(&mut cx, "pb-imp-run");
    settle(&mut cx, &state);
    let name = state.read_with(&cx, |s, _| s.imported_name().map(str::to_owned));
    assert_eq!(name.as_deref(), Some("props/b.mdl"));
    assert!(state.read_with(&cx, |s, _| s.import.overwrite && s.import.z_up));
}
