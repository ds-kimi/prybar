//! The Export screen: buttons wait without a model, then export,
//! render, list dependencies and bundle through simulated clicks.

pub(super) mod steps;

use gpui::TestAppContext;

use super::{open_sample, window};
use crate::state::batch::ItemState;
use steps::{click, point_outputs, settle, show};

/// With nothing open the run buttons do nothing; the screen still draws.
#[gpui::test]
fn export_waits_for_a_model(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx, false);
    show(&mut cx, &state);
    assert!(cx.debug_bounds("pb-exp-run").is_some());
    for id in ["pb-exp-run", "pb-render", "pb-deps", "pb-bundle"] {
        click(&mut cx, id);
    }
    let (jobs, running) = state.read_with(&cx, |s, _| (s.jobs.len(), s.batch.export.running));
    assert!((jobs, running) == (0, false));
    assert!(cx.debug_bounds("pb-exp-items").is_none());
}

/// Switches flip their option, and Export lists then marks the model.
#[gpui::test]
fn export_runs_and_lists_items(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx, false);
    open_sample(&state, &mut cx);
    let dir = tempfile::tempdir().expect("tempdir");
    point_outputs(&mut cx, dir.path());
    show(&mut cx, &state);
    click(&mut cx, "pb-exp-text");
    click(&mut cx, "pb-exp-lods");
    click(&mut cx, "pb-exp-physics");
    click(&mut cx, "pb-exp-noinc");
    let on = |s: &crate::state::AppState| {
        let x = &s.export;
        x.text && x.lods && x.physics && x.no_includes
    };
    assert!(state.read_with(&cx, |s, _| on(s)));
    click(&mut cx, "pb-exp-run");
    settle(&mut cx);
    let items = state.read_with(&cx, |s, _| s.batch.export.items.clone());
    assert!(!items.is_empty(), "models listed");
    let done = |i: &crate::state::batch::BatchItem| i.state == ItemState::Done;
    assert!(items.iter().all(done), "{items:?}");
    assert!(cx.debug_bounds("pb-exp-items").is_some());
}

/// Render shows the picture and its missing list; Dependencies lists
/// files; Bundle writes them and says so.
#[gpui::test]
fn render_deps_and_bundle(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx, false);
    open_sample(&state, &mut cx);
    state.update(&mut cx, |s, _| s.selected = Some(0));
    let dir = tempfile::tempdir().expect("tempdir");
    point_outputs(&mut cx, dir.path());
    show(&mut cx, &state);
    click(&mut cx, "pb-deps");
    settle(&mut cx);
    assert!(cx.debug_bounds("pb-deps-list").is_some());
    click(&mut cx, "pb-bundle");
    settle(&mut cx);
    assert!(cx.debug_bounds("pb-bundled").is_some());
    assert!(dir.path().join("bundle").exists());
    click(&mut cx, "pb-render");
    settle(&mut cx);
    assert!(cx.debug_bounds("pb-render-image").is_some());
    assert!(
        cx.debug_bounds("pb-render-ok").is_some() || cx.debug_bounds("pb-render-missing").is_some()
    );
}
