use gpui::TestAppContext;

use super::changes::{png, work_png};
use super::{click, open, wait};

/// Edit externally extracts the work folder under the skins home and
/// opens the PNG (tests never start an app).
#[gpui::test]
fn edit_externally_extracts_and_opens(cx: &mut TestAppContext) {
    let mut o = open(cx);
    click(&mut o.cx, "pb-skin-edit");
    assert!(work_png(&o).starts_with(&o.home));
    let note = o.view.read_with(&o.cx, |v, _| v.skins.note.clone());
    assert!(
        matches!(&note, Some((n, false)) if n.starts_with("Opened")),
        "{note:?}"
    );
}

/// A save from another app reaches the slot, the 2D preview and the 3D texture within a second,
/// with the UI-thread part of a 2048 texture inside one 16 ms frame.
#[gpui::test]
fn a_file_changed_on_disk_updates_the_slot_and_the_3d_view(cx: &mut TestAppContext) {
    let mut o = open(cx);
    click(&mut o.cx, "pb-skin-edit");
    png(&work_png(&o), [200, 10, 10], 2048);
    wait(&mut o.cx, 1000);
    let (live, edited, ms, shown) = o.view.read_with(&o.cx, |v, _| {
        let s = &v.skins;
        let shown = v.shown.as_ref().map(|s| s.width);
        let live = s.live.contains_key(&0);
        (live, s.changed.len(), s.last_update_ms, shown)
    });
    assert!(live && edited == 1, "slot updated and marked edited");
    assert_eq!(shown, Some(2048), "the 2D preview shows the new file");
    eprintln!("live update of a 2048 texture: {ms:.2} ms on the UI thread");
    assert!(ms < 16.0, "{ms} ms");
    assert!(
        o.dock.read_with(&o.cx, |d, _| d.live.contains(&0)),
        "3D slot updated"
    );
    o.cx.update(|w, _| w.refresh());
    o.cx.run_until_parked();
    assert!(o.cx.debug_bounds("pb-skin-badge-edited").is_some());
}
