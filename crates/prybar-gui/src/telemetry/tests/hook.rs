use std::sync::atomic::{AtomicUsize, Ordering};

use gpui::TestAppContext;

static HOOKED: AtomicUsize = AtomicUsize::new(0);

/// PRIVACY.md: nothing is queued before the notice is answered, crash
/// reports included; "Keep on" starts catching them, once.
#[gpui::test]
fn crashes_are_caught_only_after_the_answer(cx: &mut TestAppContext) {
    let _serial = super::SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (_dir, state, mut cx) = super::first_launch(cx);
    let hooked = || HOOKED.load(Ordering::SeqCst);
    state.update(&mut cx, |s, cx| {
        s.privacy.hook = |_, _| {
            HOOKED.fetch_add(1, Ordering::SeqCst);
        };
        s.hook_crashes();
        assert_eq!(hooked(), 0, "the notice is still open");
        s.privacy.blocked = Some("DO_NOT_TRACK is set");
        s.answer_notice(true, cx);
        assert_eq!(hooked(), 0, "a kill switch wins");
        s.privacy.blocked = None;
        s.answer_notice(true, cx);
        s.set_telemetry(true, cx);
        assert_eq!(hooked(), 1);
    });
    cx.run_until_parked();
}
