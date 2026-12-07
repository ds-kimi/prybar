//! Export screen: glTF files, a PNG render and the dependency list of
//! the open model (or a folder), each with its own run button.

mod deps;
mod gltf;
mod render;

use gpui::{div, prelude::*, px, AnyElement, Context};

use super::super::widgets;
use super::super::widgets::Tipped as _;
use crate::app::{Forms, Root};
use crate::state::AppState;
use crate::theme::prybar::Tokens;

const NOTHING: &str = "Open a model, or choose a folder on the Decompile screen";

pub fn view(s: &AppState, f: &Forms, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let input = s
        .input_arg()
        .map_or_else(|| NOTHING.into(), |a| a.trim_end_matches(':').to_owned());
    div()
        .flex()
        .flex_col()
        .gap_3()
        .max_w(px(640.))
        .child(widgets::heading("Export"))
        .child(div().text_color(t.muted).child(
            "Take a model out of Source: a glTF file for Blender, a picture, or the files it needs.",
        ))
        .child(widgets::readonly("Input", input, t).debug_selector(|| "pb-exp-input".into()))
        .child(widgets::field("Output folder", &f.export_out, t).debug_selector(|| "pb-exp-out".into()))
        .child(gltf::view(s, t, cx))
        .child(render::view(s, t, cx))
        .child(deps::view(s, f, t, cx))
        .into_any_element()
}

/// A switch that flips one field of the export panel.
pub(super) fn toggle(
    id: &'static str,
    label: &'static str,
    on: bool,
    tip: &'static str,
    flip: fn(&mut AppState),
    t: Tokens,
    cx: &Context<Root>,
) -> AnyElement {
    widgets::switch(id, label, on, t)
        .debug_selector(move || id.into())
        .tip(tip, t)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.state.update(cx, |s, cx| {
                flip(s);
                cx.notify();
            })
        }))
        .into_any_element()
}

/// A primary run button; the caller adds its tooltip.
pub(super) fn run_button(
    id: &'static str,
    label: &'static str,
    ready: bool,
    t: Tokens,
) -> gpui::Stateful<gpui::Div> {
    widgets::button(id, label, widgets::Kind::Primary, ready, t).debug_selector(move || id.into())
}

/// The materials a render drew as the pink and black checker.
pub(super) fn missing_list(names: &[String], t: Tokens) -> AnyElement {
    if names.is_empty() {
        return div()
            .debug_selector(|| "pb-render-ok".into())
            .text_color(t.success)
            .child("Every material found")
            .into_any_element();
    }
    let rows = names
        .iter()
        .map(|m| div().text_color(t.danger).child(m.clone()));
    div()
        .debug_selector(|| "pb-render-missing".into())
        .flex()
        .flex_col()
        .child(
            div()
                .text_color(t.muted)
                .child("Drawn as a pink and black checker, not found:"),
        )
        .children(rows)
        .into_any_element()
}
