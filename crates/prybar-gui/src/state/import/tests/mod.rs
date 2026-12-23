mod fake;

pub(crate) use fake::import;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::TestAppContext;

use super::Request;
use crate::state::batch::ItemState;
use crate::state::Screen;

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
    for name in ["a_error.glb", "b_bad.glb", "c.glb", "d.glb"] {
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
        let failed = |i: &&ItemState| matches!(i, ItemState::Failed(_));
        assert!(states[..2].iter().all(failed));
        assert_eq!(states[2..], [&ItemState::Done, &ItemState::Done]);
        assert!(s.recent.is_empty(), "a folder is no recent file");
        // `c` and `d` made the same .mdl: the game has the one of `d`.
        assert_eq!(s.import.shown, 2, "models: a_error, c, d");
        let shown = s.imported_shown().expect("a compiled model");
        assert_eq!(shown.path, tmp.path().join("sample.mdl"));
        assert_eq!(shown.with, Some(tmp.path().join("out")));
    });
}

/// Full size shows the import only when opened from its 3D view; the
/// palette's 3D preview is the open document's. A refused file is no
/// recent one.
#[gpui::test]
fn full_size_is_the_imports_only_from_its_view(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let tmp = tempfile::tempdir().expect("tempdir");
    let file = |n: &str| tmp.path().join(n);
    for name in ["c.glb", "d.glb"] {
        std::fs::write(file(name), b"").expect("written");
    }
    let state = crate::state::tests::fake_state(cx);
    state.update(cx, |s, cx| {
        s.give_import(file("c.glb"), cx);
        s.give_import(file("d.glb"), cx);
        assert_eq!(s.recent, [file("c.glb")]);
        s.import.compile = true;
        s.run_import(request(tmp.path()), cx);
    });
    cx.run_until_parked();
    state.update(cx, |s, cx| {
        assert!(s.imported_shown().is_some());
        s.navigate(Screen::ModelPreview, cx);
        assert_eq!(s.imported_shown(), None);
        s.import.full = true;
        assert!(s.imported_shown().is_some());
    });
}

/// Files given at once: the first is taken and the user is told. Cancel
/// on Import leaves the other screens' runs alone, and theirs leaves it.
#[gpui::test]
fn one_input_and_a_cancel_of_its_own(cx: &mut TestAppContext) {
    let state = crate::state::tests::fake_state(cx);
    state.update(cx, |s, cx| {
        s.give_import("/m/a.glb".into(), cx);
        s.give_import("/m/b.glb".into(), cx);
        assert_eq!(s.import.given.as_deref(), Some(Path::new("/m/a.glb")));
        assert_eq!(s.toasts.len(), 1);
        let set = |c: &std::sync::Arc<AtomicBool>| c.load(Ordering::Relaxed);
        s.cancel_batch();
        assert!(!set(&s.batch.import.cancel));
        s.batch.decompile = Default::default();
        s.cancel_import();
        assert!(set(&s.batch.import.cancel) && !set(&s.batch.decompile.cancel));
    });
}
