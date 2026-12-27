use gpui::TestAppContext;
use prybar_update::Status;

use super::backend;
use crate::update::Phase;

/// "Check now" with a download waiting, offline or not: the restart stays
/// on offer and nothing is downloaded twice.
#[gpui::test]
fn checking_again_keeps_the_restart(cx: &mut TestAppContext) {
    let (state, mut cx) = crate::designs::prybar::tests::window(cx, false);
    state.update(&mut cx, |s, cx| {
        s.updates.backend = backend(true);
        s.check_updates(false, cx);
    });
    cx.run_until_parked();
    let phase = |cx: &gpui::VisualTestContext| state.read_with(cx, |s, _| s.updates.phase.clone());
    assert_eq!(phase(&cx), Phase::Ready);
    let checks = [backend(true).check, || Status::Unknown("offline".into())];
    for check in checks {
        state.update(&mut cx, |s, cx| {
            s.updates.backend.check = check;
            s.updates.backend.download = |_, _| Err("downloaded twice".into());
            s.check_updates(true, cx);
        });
        cx.run_until_parked();
        assert_eq!(phase(&cx), Phase::Ready);
    }
}
