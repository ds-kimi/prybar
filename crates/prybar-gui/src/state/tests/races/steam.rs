use gpui::TestAppContext;

use crate::state::tests::{fake, fake_state};
use crate::state::tools::Thumb;

/// Clearing the content field while its folder is checked: the answer is
/// about nothing on screen any more.
#[gpui::test]
fn a_late_folder_check_is_dropped(cx: &mut TestAppContext) {
    let state = fake_state(cx);
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().display().to_string();
    state.update(cx, |s, cx| {
        s.check_content(&path, cx);
        s.check_content("", cx);
    });
    cx.run_until_parked();
    state.read_with(cx, |s, _| assert!(s.tools.steam.addon.is_none()));
    state.update(cx, |s, cx| s.check_content(&path, cx));
    cx.run_until_parked();
    state.read_with(cx, |s, _| assert!(s.tools.steam.addon.is_some()));
}

/// A new preview has a new address, so its picture is fetched again.
#[gpui::test]
fn a_changed_preview_is_fetched_again(cx: &mut TestAppContext) {
    let state = fake_state(cx);
    state.update(cx, |s, cx| s.refresh_steam(cx));
    cx.run_until_parked();
    state.update(cx, |s, cx| {
        s.tools.steam.items[0].preview_url = Some("https://ok/old.jpg".into());
        let thumbs = &mut s.tools.steam.catalog.thumbs;
        thumbs.insert(7, Thumb::Ready("old.jpg".into()));
        thumbs.insert(8, Thumb::Missing);
        s.refresh_steam(cx);
    });
    cx.run_until_parked();
    state.read_with(cx, |s, _| {
        assert_eq!(s.tools.steam.items[0].preview_url, fake::item().preview_url);
        let thumbs = &s.tools.steam.catalog.thumbs;
        assert_eq!((thumbs.get(&7), thumbs.len()), (None, 1));
    });
}
