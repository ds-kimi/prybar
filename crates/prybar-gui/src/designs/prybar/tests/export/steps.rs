//! Click and wait helpers for the Export screen tests.

use gpui::{Modifiers, VisualTestContext};

use super::super::forms;
use crate::state::{AppState, Screen};

pub(in super::super) fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let b = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} drawn"));
    cx.simulate_mouse_move(b.center(), None, Modifiers::none());
    cx.simulate_click(b.center(), Modifiers::none());
    cx.run_until_parked();
}

/// Waits for background jobs: the run is real, only the window is fake.
pub(super) fn settle(cx: &mut VisualTestContext) {
    for _ in 0..200 {
        cx.run_until_parked();
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

pub(super) fn show(cx: &mut VisualTestContext, state: &gpui::Entity<AppState>) {
    state.update(cx, |s, cx| s.navigate(Screen::Export, cx));
    cx.run_until_parked();
}

pub(super) fn point_outputs(cx: &mut VisualTestContext, dir: &std::path::Path) {
    let f = forms(cx);
    let (out, bundle) = (dir.join("out"), dir.join("bundle"));
    f.export_out
        .update(cx, |i, cx| i.set_text(&out.display().to_string(), cx));
    f.bundle_out
        .update(cx, |i, cx| i.set_text(&bundle.display().to_string(), cx));
}
