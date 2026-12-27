use std::sync::atomic::Ordering;

use gpui::TestAppContext;

use crate::state::batch::ItemState;
use crate::state::tests::{fake, fake_state};
use crate::state::Screen;

/// Cancel on one screen leaves the run of another alone.
#[gpui::test]
fn cancel_stops_only_its_screen(cx: &mut TestAppContext) {
    let state = fake_state(cx);
    state.update(cx, |s, _| {
        s.screen = Screen::Export;
        s.cancel_batch();
        let b = &s.batch;
        let set = [&b.export, &b.decompile, &b.compile].map(|r| r.cancel.load(Ordering::Relaxed));
        assert_eq!(set, [true, false, false]);
    });
}

/// The run could not start: no item stays "Queued" for good.
#[gpui::test]
fn a_refused_run_fails_its_items(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let state = fake_state(cx);
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("a.qc"), "$modelname a.mdl").expect("qc");
    state.update(cx, |s, cx| {
        s.tools.games = fake::games(1);
        s.tools.backend.compile_batch = |_, _, _, _, _| Err("no studiomdl path".into());
        s.compile_folder(dir.path().into(), cx);
    });
    cx.run_until_parked();
    state.read_with(cx, |s, _| {
        let states: Vec<_> = s.batch.compile.items.iter().map(|i| &i.state).collect();
        assert_eq!(states, [&ItemState::Failed("no studiomdl path".into())]);
    });
}
