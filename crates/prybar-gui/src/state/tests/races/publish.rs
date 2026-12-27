use gpui::TestAppContext;
use prybar_workshop::{ListedItem, PublishReport};

use crate::state::tests::{fake, fake_state};
use crate::state::tools::PublishForm;

/// A popup opened on another item while a dry run or an upload is out: no
/// second one starts, the folder stays with its own item, a dry run is
/// not told as published, and the new popup shows no outcome of the old.
#[gpui::test]
fn another_popup_leaves_the_upload_alone(cx: &mut TestAppContext) {
    let state = fake_state(cx);
    let dir = tempfile::tempdir().expect("tempdir");
    // The fake data folder outlives a test run, and its links with it.
    state.update(cx, |s, _| drop(s.links().0.remove(&5)));
    let form = |id: &str, content: String| PublishForm {
        item_id: id.into(),
        title: "Crate".into(),
        content,
        ..PublishForm::default()
    };
    for dry in [true, false] {
        state.update(cx, |s, cx| {
            s.tools.steam.game = Some(4000);
            s.publish(form("5", dir.path().display().to_string()), dry, cx);
            s.reset_publish();
            assert!(s.tools.publish.running, "still uploading");
            s.publish(form("6", String::new()), false, cx);
        });
        cx.run_until_parked();
        state.update(cx, |s, _| {
            assert!(!s.tools.publish.running && s.tools.publish.outcome.is_none());
            let told = s.toasts.last().map(|t| t.text.contains("Published"));
            assert_eq!(told, Some(!dry));
            let linked = s.links().0.get(&5).map(|p| p.as_path());
            assert_eq!(linked, (!dry).then_some(dir.path()));
            s.reset_publish();
        });
    }
}

thread_local! {
    static LISTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn list(_: u32) -> Result<Vec<ListedItem>, String> {
    LISTED.with(|c| c.set(c.get() + 1));
    Ok(vec![fake::item()])
}

/// An upload that ends while the list is being read: that list may lack
/// the new item, so it is read again.
#[gpui::test]
fn publishing_during_a_refresh_reads_the_list_again(cx: &mut TestAppContext) {
    let state = fake_state(cx);
    state.update(cx, |s, cx| {
        s.tools.backend.items = list;
        s.refresh_steam(cx);
        s.tools.steam.game = Some(4000);
        s.tools.publish.running = true;
        let report = PublishReport {
            dry_run: false,
            item_id: Some(42),
            created: true,
            needs_legal_agreement: false,
        };
        s.published(Ok(report), cx);
    });
    cx.run_until_parked();
    assert_eq!(LISTED.with(|c| c.get()), 2);
}
