use std::time::Duration;

use gpui::TestAppContext;

use crate::state::tests::{fake_item::ASKED, fake_state};

/// Item 8 answers "busy, wait 30 s". Clicking away and back must not ask
/// Steam again before that; after it, the selected item asks on its own.
#[gpui::test]
fn clicking_back_keeps_the_busy_wait(cx: &mut TestAppContext) {
    let state = fake_state(cx);
    let asked = || ASKED.with(|c| c.get());
    let start = asked();
    let settle = |cx: &mut TestAppContext, secs: u64| {
        cx.executor().advance_clock(Duration::from_secs(secs));
        cx.run_until_parked();
    };
    state.update(cx, |s, cx| s.select_item(8, cx));
    settle(cx, 1);
    assert_eq!(asked() - start, 1);
    state.update(cx, |s, cx| {
        s.select_item(8, cx);
        s.select_item(8, cx);
    });
    settle(cx, 5);
    assert_eq!(asked() - start, 1, "still inside the wait");
    settle(cx, 30);
    assert_eq!(asked() - start, 2, "asked once it passed");
}
