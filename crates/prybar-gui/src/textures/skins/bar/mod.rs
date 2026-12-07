//! Under the preview of a model's slot: Edit externally, Replace…,
//! Revert and Build…, the UV and compressed toggles, and the Build panel.

mod panel;

use gpui::{div, prelude::*, AnyElement, Context, Div};

use super::tip;
use crate::designs::{button, Kind, Tipped as _};
use crate::textures::view::{chip, TextureView};
use crate::theme::prybar::Tokens;

pub use panel::build_panel;

type Act = fn(&mut TextureView, &mut Context<TextureView>);

/// id, label, what it does.
const ACTIONS: [(&str, &str, Act); 4] = [
    ("pb-skin-edit", "Edit externally", |v, cx| {
        v.edit_externally(cx)
    }),
    ("pb-skin-replace", "Replace…", |v, cx| v.replace_pick(cx)),
    ("pb-skin-revert", "Revert", |v, cx| v.revert(cx)),
    ("pb-skin-build", "Build…", |v, cx| v.toggle_build(cx)),
];

/// The slot's action row, then what is running or the last outcome.
pub fn actions(v: &TextureView, t: &Tokens, cx: &mut Context<TextureView>) -> Div {
    let s = &v.skins;
    let uv = chip("pb-skin-uv", "UV", s.uv, t, cx, |v, cx| {
        (v.skins.uv = !v.skins.uv, v.refresh(cx)).1
    });
    let packed = chip(
        "pb-skin-compressed",
        "Compressed",
        s.compressed,
        t,
        cx,
        |v, cx| (v.skins.compressed = !v.skins.compressed, v.refresh(cx)).1,
    );
    let row = div().flex().flex_wrap().items_center().gap_2();
    let row = row
        .children(buttons(v, t, cx))
        .child(div().w_2())
        .child(uv)
        .child(packed);
    let note = s.busy.map(|b| (format!("{b}…"), false)).or(s.note.clone());
    let note = note.map(|(n, bad)| {
        let line = div()
            .debug_selector(|| "pb-skin-note".into())
            .text_xs()
            .truncate();
        line.text_color(if bad { t.danger } else { t.muted })
            .child(n)
    });
    div().flex().flex_col().gap_1().child(row).children(note)
}

/// Each enabled when it can act: a texture to edit, an edit to revert,
/// a work folder to build; none while something runs.
fn buttons(v: &TextureView, t: &Tokens, cx: &mut Context<TextureView>) -> Vec<AnyElement> {
    let s = &v.skins;
    let slot = v.set.as_ref().and_then(|set| set.slots.get(v.selected));
    let has_file = slot.is_some_and(|x| x.info.is_some());
    let free = s.busy.is_none();
    let edited = s.live.contains_key(&v.selected);
    let on = [has_file, has_file, edited, s.work.is_some()].map(|b| b && free);
    let one = |((id, label, act), on): ((&'static str, &str, Act), bool),
               cx: &mut Context<TextureView>| {
        button(id, label, Kind::Secondary, on, *t)
            .debug_selector(move || id.into())
            .tip(tip(id), *t)
            .when(on, |el| {
                el.on_click(cx.listener(move |v, _, _, cx| act(v, cx)))
            })
            .into_any_element()
    };
    ACTIONS.into_iter().zip(on).map(|a| one(a, cx)).collect()
}
