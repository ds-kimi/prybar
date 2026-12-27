use gpui::TestAppContext;

use super::window;
use crate::actions::MOD;
use crate::state::Screen;

/// Escape closes the search and stays; only the next one goes back.
#[gpui::test]
fn escape_closes_search_before_leaving(cx: &mut TestAppContext) {
    let (state, mut cx) = window(cx);
    state.update(&mut cx, |s, cx| s.navigate(Screen::Package, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes(&format!("{MOD}-f escape"));
    state.read_with(&cx, |s, _| {
        assert_eq!((s.search.clone(), s.screen), (None, Screen::Package));
    });
    cx.simulate_keystrokes("escape");
    assert_eq!(state.read_with(&cx, |s, _| s.screen), Screen::Home);
}
