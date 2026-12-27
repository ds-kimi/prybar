use std::time::Duration;

use gpui::TestAppContext;

use super::{click, open, Open};
use crate::viewport::view::Status;

/// Waits for the 3D view's first frame. Its render thread is a real one and
/// can take seconds on a busy GPU; CI machines may have none (`false`).
fn has_frame(o: &mut Open) -> bool {
    for _ in 0..1200 {
        o.cx.update(|w, _| w.refresh());
        o.cx.run_until_parked();
        match o.dock.read_with(&o.cx, |d, _| d.status.clone()) {
            Status::Ready => return true,
            Status::Failed(e) if e.starts_with("No GPU") => {
                eprintln!("3D part skipped: {e}");
                return false;
            }
            Status::Failed(e) => panic!("{e}"),
            _ => std::thread::sleep(Duration::from_millis(25)),
        }
    }
    panic!("no frame in 30 seconds");
}

/// Tabs per family and a thumbnail per slot; a tab turns the 3D view.
#[gpui::test]
fn grid_shows_families_and_slots(cx: &mut TestAppContext) {
    let mut o = open(cx);
    o.cx.update(|w, _| w.refresh());
    o.cx.run_until_parked();
    for id in [
        "pb-skin-grid",
        "pb-skin-tab-0",
        "pb-skin-tab-1",
        "pb-skin-slot-0",
        "pb-skin-dock",
    ] {
        assert!(o.cx.debug_bounds(id).is_some(), "{id} drawn");
    }
    let thumb = |v: &crate::textures::view::TextureView| v.skins.thumbs.contains_key(&0);
    assert!(o.view.read_with(&o.cx, |v, _| thumb(v)));
    click(&mut o.cx, "pb-skin-tab-1");
    assert_eq!(o.dock.read_with(&o.cx, |d, _| d.pick.skin), 1);
    click(&mut o.cx, "pb-skin-tab-0");
    click(&mut o.cx, "pb-skin-uv");
    assert!(o
        .view
        .read_with(&o.cx, |v, _| v.skins.uv && v.shown.is_some()));
}

/// The family follows the 3D view's skin chip, drawn once a frame is there.
#[gpui::test]
fn grid_and_skin_stay_in_step_with_the_3d_view(cx: &mut TestAppContext) {
    let mut o = open(cx);
    if !has_frame(&mut o) {
        return;
    }
    click(&mut o.cx, "pb-skin-tab-1");
    click(&mut o.cx, "pb-vp-skin");
    assert_eq!(o.dock.read_with(&o.cx, |d, _| d.pick.skin), 0);
    assert_eq!(o.view.read_with(&o.cx, |v, _| v.skins.family), 0);
    assert!(
        o.cx.debug_bounds("pb-skin-slot-0").is_some(),
        "family 0 shows its slot again"
    );
}
