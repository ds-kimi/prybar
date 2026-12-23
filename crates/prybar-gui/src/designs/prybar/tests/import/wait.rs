use gpui::{Entity, VisualTestContext};

use crate::state::AppState;

/// Waits for the import, which is real work on other threads.
pub(super) fn settle(cx: &mut VisualTestContext, state: &Entity<AppState>) {
    for _ in 0..400 {
        cx.run_until_parked();
        if !state.read_with(cx, |s, _| s.batch.import.running) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    panic!("the import never ended");
}

/// The real import instead of the fake one, for no game: writing a
/// project needs none.
pub(super) fn for_real(cx: &mut VisualTestContext, state: &Entity<AppState>) {
    state.update(cx, |s, cx| {
        s.tools.backend.import = crate::state::import::import;
        s.tools.games.clear();
        cx.notify();
    });
    cx.run_until_parked();
}
