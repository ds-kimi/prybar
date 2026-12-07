//! Around the preview of a lone texture: the source/compressed toggle,
//! the lines that compare both, and the save buttons.

use gpui::{div, prelude::*, Context, Div, SharedString};

use super::{Editor, Encoding, Side};
use crate::designs::{button, Kind, Tipped as _};
use crate::textures::view::{chip, TextureView};
use crate::theme::prybar::Tokens;

type Act = fn(&mut TextureView, &mut Context<TextureView>);

/// Two chips: the file as opened, or what the settings make of it.
pub fn sides(ed: &Editor, t: &Tokens, cx: &mut Context<TextureView>) -> Div {
    let on = ed.side == Side::Source;
    let src = chip("pb-tex-side-source", "Source", on, t, cx, |v, cx| {
        v.set_side(Side::Source, cx)
    });
    let out = chip("pb-tex-side-out", "Compressed", !on, t, cx, |v, cx| {
        v.set_side(Side::Compressed, cx)
    });
    div().flex().gap_1().child(src).child(out)
}

/// Source and result side by side in words, then notes and the last save.
pub fn facts(ed: &Editor) -> Vec<(SharedString, bool)> {
    let source = ed.source.as_ref().map(|s| {
        let (w, h) = (s.image.width, s.image.height);
        let what = s.vtf.as_ref().map_or(String::new(), |v| {
            let h = &v.header;
            format!(" · {} · 7.{} · {} mips", v.format_name(), h.minor, h.mips)
        });
        let size = super::size(s.bytes);
        (format!("Source: {} {w}×{h}{what} · {size}", s.kind), false)
    });
    let lines = source.into_iter().chain(result(&ed.encoding));
    let lines = lines.chain(ed.saved.clone());
    lines.map(|(l, bad)| (l.into(), bad)).collect()
}

fn result(e: &Encoding) -> Vec<(String, bool)> {
    let o = match e {
        Encoding::Idle => return Vec::new(),
        Encoding::Busy => return vec![("Compressed: encoding…".into(), false)],
        Encoding::Failed(e) => return vec![(e.clone(), true)],
        Encoding::Cancelled => return vec![(CANCELLED.into(), false)],
        Encoding::Done(o) => o,
    };
    let h = &o.vtf.header;
    let size = super::size(o.bytes.len() as u64);
    let (w, ht, f, m) = (h.width, h.height, o.format, h.mips);
    let line = format!(
        "Compressed: {w}×{ht} · {f} · 7.{} · {m} mips · {size}",
        h.minor
    );
    let resized = o.resized_from.map(|[w, h]| format!("Resized from {w}×{h}"));
    let notes = resized.into_iter().chain(o.notes.iter().cloned());
    [line]
        .into_iter()
        .chain(notes)
        .map(|n| (n, false))
        .collect()
}

const CANCELLED: &str = "Encoding cancelled: change a setting to encode again";

/// id, label, tooltip, what it does.
const ACTIONS: [(&str, &str, &str, Act); 4] = [
    (
        "pb-tex-save",
        "Save as VTF…",
        "Write the compressed result to a .vtf file",
        |v, cx| v.save_vtf(cx),
    ),
    (
        "pb-tex-save-flags",
        "Save flags…",
        "Write only the flag changes; pixels stay byte for byte",
        |v, cx| v.save_flags(cx),
    ),
    (
        "pb-tex-export",
        "Export PNG…",
        "Write the side on screen at full size as a PNG",
        |v, cx| v.export_png(cx),
    ),
    (
        "pb-tex-cancel",
        "Cancel",
        "Stop the running encode",
        |v, cx| v.cancel_encode(cx),
    ),
];

/// Save as VTF, Save flags (VTF only), Export PNG, and Cancel while busy.
pub fn actions(ed: &Editor, t: &Tokens, cx: &mut Context<TextureView>) -> Div {
    let is_vtf = ed.source.as_ref().is_some_and(|s| s.vtf.is_some());
    // (enabled, shown) per action, in ACTIONS order.
    let state = [
        (ed.output().is_some(), true),
        (true, is_vtf),
        (ed.picture().is_some(), true),
        (true, ed.busy()),
    ];
    let shown = ACTIONS.into_iter().zip(state).filter(|(_, (_, s))| *s);
    let buttons = shown.map(|((id, label, tip, act), (on, _))| {
        button(id, label, Kind::Secondary, on, *t)
            .debug_selector(move || id.into())
            .tip(tip, *t)
            .when(on, |el| {
                el.on_click(cx.listener(move |v, _, _, cx| act(v, cx)))
            })
    });
    div().flex().flex_wrap().gap_2().children(buttons)
}
