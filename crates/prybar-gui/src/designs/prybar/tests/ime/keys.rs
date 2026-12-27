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

/// A focused field at rest asks for no frames: the caret blinks by a
/// timer, not by drawing the window over and over.
#[gpui::test]
fn a_still_field_draws_nothing(cx: &mut TestAppContext) {
    let (t, mut cx) = title(cx);
    let cx = &mut cx;
    let frame = |cx: &mut gpui::VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(50));
        let ran = cx.update(|w, cx| w.simulate_next_frame(cx));
        cx.run_until_parked();
        ran
    };
    (0..20).for_each(|_| _ = frame(cx));
    let asked: usize = (0..20).map(|_| frame(cx)).sum();
    assert_eq!(asked, 0);
    let lit: Vec<bool> = (0..20)
        .map(|_| {
            frame(cx);
            t.read_with(cx, |i, _| i.caret_lit())
        })
        .collect();
    assert_eq!(lit.iter().filter(|l| **l).count(), 12, "{lit:?}");
}
