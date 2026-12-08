//! The Textures screen fits under its heading: the slot actions stay in
//! a short window instead of ending a heading's height below it.

use gpui::{px, size, TestAppContext};

use super::super::{open_sample, window};
use super::inside;
use crate::state::Screen;

#[gpui::test]
fn slot_actions_stay_in_the_window(cx: &mut TestAppContext) {
    let (w, h) = (900., 420.);
    let (state, mut cx) = window(cx, false);
    cx.simulate_resize(size(px(w), px(h)));
    open_sample(&state, &mut cx);
    state.update(&mut cx, |s, cx| s.navigate(Screen::TexturePreview, cx));
    cx.run_until_parked();
    cx.update(|win, _| win.refresh());
    cx.run_until_parked();
    for id in ["pb-skin-edit", "pb-skin-build", "pb-skin-grid"] {
        let b = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn"));
        assert!(inside(b, w, h), "{id} inside {w}x{h}: {b:?}");
    }
}
