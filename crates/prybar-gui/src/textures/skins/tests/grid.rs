use gpui::TestAppContext;

use super::real::settle;
use super::{click, open};

/// Tabs per family, a thumbnail per slot, and the family follows the
/// 3D view's skin chip both ways.
#[gpui::test]
fn grid_and_skin_stay_in_step_with_the_3d_view(cx: &mut TestAppContext) {
    let mut o = open(cx);
    // The skin chip is drawn with the first frame.
    settle(&mut o.cx, &o.dock, None);
    for id in [
        "pb-skin-grid",
        "pb-skin-tab-0",
        "pb-skin-tab-1",
        "pb-skin-slot-0",
        "pb-skin-dock",
    ] {
        assert!(o.cx.debug_bounds(id).is_some(), "{id} drawn");
    }
    assert!(o
        .view
        .read_with(&o.cx, |v, _| v.skins.thumbs.contains_key(&0)));
    click(&mut o.cx, "pb-skin-tab-1");
    assert_eq!(o.dock.read_with(&o.cx, |d, _| d.pick.skin), 1);
    click(&mut o.cx, "pb-vp-skin");
    assert_eq!(o.dock.read_with(&o.cx, |d, _| d.pick.skin), 0);
    assert_eq!(o.view.read_with(&o.cx, |v, _| v.skins.family), 0);
    assert!(
        o.cx.debug_bounds("pb-skin-slot-0").is_some(),
        "family 0 shows its slot again"
    );
    click(&mut o.cx, "pb-skin-uv");
    assert!(o
        .view
        .read_with(&o.cx, |v, _| v.skins.uv && v.shown.is_some()));
}
