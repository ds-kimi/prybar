//! Where the compiled model goes: the game, next to the QC, or a folder.

use gpui::{div, prelude::*, AnyElement, App, Context};
use prybar_service::tools::Destination;

use super::super::super::widgets::{self, Kind, Tipped as _};
use crate::app::{Forms, Root};
use crate::state::AppState;
use crate::theme::prybar::Tokens;

type Make = fn() -> Destination;

/// Id, label, tooltip and what a click picks.
const ROWS: [(&str, &str, &str, Make); 3] = [
    (
        "pb-to-game",
        "Game folder",
        "The models folder of the game, ready to use there",
        || Destination::Game,
    ),
    (
        "pb-to-beside",
        "Subfolder of the QC",
        "A folder named compiled next to each QC; the game is not touched",
        || Destination::BesideQc,
    ),
    (
        "pb-to-folder",
        "Another folder",
        "A folder you choose; the game is not touched",
        || Destination::Folder(Default::default()),
    ),
];

pub fn view(s: &AppState, f: &Forms, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let now = std::mem::discriminant(&s.batch.compile_to);
    let rows = ROWS.into_iter().map(|(id, label, tip, make)| {
        widgets::row(id, std::mem::discriminant(&make()) == now, t)
            .debug_selector(move || id.into())
            .tip(tip, t)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.update(cx, |s, cx| {
                    s.batch.compile_to = make();
                    cx.notify();
                })
            }))
            .child(label)
    });
    div()
        .flex()
        .flex_col()
        .children(rows)
        .when(chosen(s), |el| el.child(folder(f, t, cx)))
        .into_any_element()
}

/// Another folder needs its path before a compile can start.
pub fn ready(s: &AppState, f: &Forms, cx: &App) -> bool {
    !chosen(s) || f.compile_out.read(cx).error().is_none()
}

fn chosen(s: &AppState) -> bool {
    matches!(s.batch.compile_to, Destination::Folder(_))
}

fn folder(f: &Forms, t: Tokens, cx: &Context<Root>) -> impl IntoElement {
    let choose = widgets::button("pb-to-pick", "Choose…", Kind::Secondary, true, t)
        .tip("Pick the folder for the compiled models", t)
        .on_click(
            cx.listener(|this, _, _, cx| this.pick_into(this.forms.compile_out.clone(), true, cx)),
        );
    let field = widgets::field("Output folder", &f.compile_out, t).flex_1();
    div()
        .pt_2()
        .flex()
        .items_end()
        .gap_2()
        .child(field)
        .child(choose)
}
