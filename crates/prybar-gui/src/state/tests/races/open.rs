use gpui::{AppContext as _, TestAppContext};

use crate::sample;
use crate::state::{AppState, Screen};

/// Whichever read ends first, the file asked for last is the one shown.
#[gpui::test(iterations = 20)]
fn last_opened_file_is_shown(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let tmp = tempfile::tempdir().expect("tempdir");
    let sample = sample::write(tmp.path()).expect("sample written");
    let state = cx.new(|_| AppState::default());
    state.update(cx, |s, cx| {
        s.open(sample.package.clone(), cx);
        s.open(sample.model.clone(), cx);
    });
    cx.run_until_parked();
    state.read_with(cx, |s, _| {
        assert_eq!((s.documents.len(), s.screen), (2, Screen::Inspector));
        let shown = s.selected.map(|ix| s.documents[ix].path());
        assert_eq!(shown, Some(sample.model.as_path()));
    });
}
