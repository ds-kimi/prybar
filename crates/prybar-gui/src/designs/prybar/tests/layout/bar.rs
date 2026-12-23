use gpui::{px, size, TestAppContext};

use super::{inside, window, SIZES};

/// Every entry of the top bar fits, Settings at the far end included.
#[gpui::test]
fn top_bar_fits_every_window(cx: &mut TestAppContext) {
    for (w, h) in SIZES {
        let (_state, mut cx) = window(cx, false);
        cx.simulate_resize(size(px(w), px(h)));
        cx.run_until_parked();
        for id in ["nav-import", "nav-download", "nav-settings"] {
            let b = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} drawn"));
            assert!(inside(b, w, h), "{id} inside {w}x{h}: {b:?}");
        }
        let last = cx.debug_bounds("nav-download").expect("drawn").right();
        let theme = cx.debug_bounds("pb-theme").expect("drawn");
        assert!(last < theme.origin.x, "no overlap at {w}x{h}");
    }
}
