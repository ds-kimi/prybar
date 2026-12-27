//! The compile log with more lines than fit.

use gpui::{Entity, TestAppContext, VisualTestContext};

use super::super::window;
use crate::state::{AppState, Screen};

/// Puts `n` lines in the log, the way a long compile leaves them.
fn fill(state: &Entity<AppState>, n: usize, running: bool, cx: &mut VisualTestContext) {
    state.update(cx, |s, cx| {
        let run = &mut s.tools.compile;
        let one = run.lines[0].clone();
        run.lines.resize(n, one);
        run.running = running;
        cx.notify();
    });
    cx.run_until_parked();
}

/// Only the lines in sight are laid out, and new ones scroll into view.
#[gpui::test]
fn a_long_log_draws_its_end_only(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx, false);
    state.update(&mut cx, |s, cx| s.navigate(Screen::Compile, cx));
    cx.run_until_parked();
    state.update(&mut cx, |s, cx| s.compile("a.qc".into(), cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("pb-log-line-0").is_some());
    fill(&state, 3000, true, &mut cx);
    let log = cx.debug_bounds("pb-log").expect("log drawn");
    let last = cx.debug_bounds("pb-log-line-2999").expect("end in sight");
    assert!(last.bottom() <= log.bottom());
    assert!(cx.debug_bounds("pb-log-line-0").is_none(), "out of sight");
    let near = cx.debug_bounds("pb-log-line-2992");
    assert!(near.is_some(), "the box is full, not one line high");
    fill(&state, 3001, false, &mut cx);
    assert!(cx.debug_bounds("pb-log-line-3000").is_some());
    for to in [Screen::Settings, Screen::Compile] {
        state.update(&mut cx, |s, cx| s.navigate(to, cx));
        cx.run_until_parked();
    }
    let end = cx.debug_bounds("pb-log-line-3000");
    assert!(end.is_some(), "still at the end after a look elsewhere");
    fill(&state, 1, false, &mut cx);
    assert!(
        cx.debug_bounds("pb-log-line-0").is_some(),
        "a new, short log"
    );
}
