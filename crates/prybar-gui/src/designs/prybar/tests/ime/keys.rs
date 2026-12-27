//! Keys that reach a field while the platform is typing into it.

use gpui::{ClipboardItem, EntityInputHandler as _, TestAppContext};

use super::title;

/// A paste in the middle of a composition ends it: its range is of the
/// text before the paste and may now cut a character in two.
#[gpui::test]
fn a_paste_ends_the_composition(cx: &mut TestAppContext) {
    let (t, mut cx) = title(cx);
    let cx = &mut cx;
    cx.update(|w, cx| {
        t.update(cx, |i, cx| {
            i.replace_and_mark_text_in_range(None, "にほ", None, w, cx)
        });
        cx.write_to_clipboard(ClipboardItem::new_string("a".into()));
    });
    cx.simulate_keystrokes("home secondary-v");
    cx.run_until_parked();
    assert_eq!(t.read_with(cx, |i, _| i.text().to_owned()), "aにほ");
}

/// On Windows AltGr is ctrl and alt together: AltGr+A types ą on a
/// Polish keyboard and must not select everything for the next letter
/// to replace, nor AltGr+Z (ż) undo.
#[cfg(not(target_os = "macos"))]
#[gpui::test]
fn altgr_letters_are_not_shortcuts(cx: &mut TestAppContext) {
    let (t, mut cx) = title(cx);
    let cx = &mut cx;
    cx.simulate_input("caf");
    cx.simulate_keystrokes("ctrl-alt-a");
    cx.simulate_input("e");
    cx.simulate_keystrokes("ctrl-alt-z");
    assert_eq!(t.read_with(cx, |i, _| i.text().to_owned()), "cafe");
}
