//! Edits that overlap: another click before the work is done.

use gpui::TestAppContext;

use super::changes::png;
use super::{click, open};

/// The first edit extracts every texture, which takes a moment; what is
/// clicked meanwhile must not change which texture is replaced.
#[gpui::test]
fn an_edit_lands_on_the_slot_it_was_made_for(cx: &mut TestAppContext) {
    let mut o = open(cx);
    let new = o.home.with_file_name("new.png");
    png(&new, [9, 9, 9], 32);
    o.view.update(&mut o.cx, |v, cx| {
        v.replace_with(0, new, cx);
        v.edit_externally(cx);
        v.select(7, cx);
    });
    o.cx.run_until_parked();
    o.view.read_with(&o.cx, |v, _| {
        assert!(v.skins.live.contains_key(&0), "{:?}", v.skins.note);
        assert_eq!(v.skins.busy, None);
    });
}

#[gpui::test]
fn an_edit_during_a_build_lets_it_finish(cx: &mut TestAppContext) {
    let mut o = open(cx);
    click(&mut o.cx, "pb-skin-edit");
    let (new, out) = (
        o.home.with_file_name("new.png"),
        o.home.with_file_name("out"),
    );
    png(&new, [9, 9, 9], 32);
    o.view.update(&mut o.cx, |v, cx| {
        v.skins.build = Some(Default::default());
        v.build_into(out, cx);
        v.replace_with(0, new, cx);
    });
    o.cx.run_until_parked();
    let busy = o.view.read_with(&o.cx, |v, _| v.skins.busy);
    assert_eq!(busy, None, "Building for ever");
}
