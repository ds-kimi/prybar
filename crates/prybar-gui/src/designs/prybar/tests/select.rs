//! The select by mouse, and keys that are not for it.

use gpui::{Modifiers, TestAppContext};

use super::{forms, window};

/// A click on the button of an open list closes it, as native ones do.
#[gpui::test]
fn a_second_click_closes_the_list(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx, false);
    super::details::new_popup(&state, &mut cx);
    let b = cx.debug_bounds("pb-pub-visibility").expect("select drawn");
    // Close to the left edge, clear of the list under the button.
    let at = b.origin + gpui::point(gpui::px(4.), gpui::px(4.));
    for open in [true, false, true] {
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
        let shown = cx.debug_bounds("pb-pub-visibility-opt-0").is_some();
        assert_eq!(shown, open);
    }
}

/// Ctrl-U is no U: only a plain letter jumps to a choice.
#[gpui::test]
fn shortcuts_do_not_change_the_choice(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx, false);
    super::details::new_popup(&state, &mut cx);
    let vis = forms(&mut cx).publish.visibility;
    let b = cx.debug_bounds("pb-pub-visibility").expect("select drawn");
    cx.simulate_click(b.center(), Modifiers::none());
    cx.simulate_keystrokes("up up enter ctrl-u");
    assert_eq!(vis.read_with(&cx, |v, _| v.current()), 0);
    cx.simulate_keystrokes("u");
    assert_eq!(vis.read_with(&cx, |v, _| v.current()), 3, "it has the keys");
}
