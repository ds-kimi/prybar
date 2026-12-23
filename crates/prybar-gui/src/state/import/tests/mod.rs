mod fake;

pub(crate) use fake::import;

use std::path::Path;

use gpui::TestAppContext;

use super::Request;
use crate::state::batch::ItemState;

fn request(dir: &Path) -> Request {
    Request {
        input: dir.display().to_string(),
        out: dir.join("out"),
        like: None,
        name: None,
        scale: None,
        fps: None,
    }
}

/// Each file ends in its own state, and the first compiled model is the
/// one the Import screen shows, searched in its project first.
#[gpui::test]
fn a_folder_settles_file_by_file(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let tmp = tempfile::tempdir().expect("tempdir");
    for name in ["a_error.glb", "b_bad.glb", "c.glb"] {
        std::fs::write(tmp.path().join(name), b"").expect("written");
    }
    let state = crate::state::tests::fake_state(cx);
    state.update(cx, |s, cx| {
        s.give_import(tmp.path().to_owned(), cx);
        s.import.compile = true;
        s.run_import(request(tmp.path()), cx);
    });
    cx.run_until_parked();
    state.read_with(cx, |s, _| {
        let states: Vec<_> = s.batch.import.items.iter().map(|i| &i.state).collect();
        assert!(matches!(
            states[..],
            [ItemState::Failed(_), ItemState::Failed(_), ItemState::Done]
        ));
        assert!(s.recent.is_empty(), "a folder is no recent file");
        let shown = s.imported_shown().expect("a compiled model");
        assert_eq!(shown.path, tmp.path().join("sample.mdl"));
        assert_eq!(shown.with, Some(tmp.path().join("out")));
    });
}
