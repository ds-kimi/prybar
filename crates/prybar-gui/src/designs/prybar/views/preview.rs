//! 3D and texture previews of the open model.

use gpui::{div, prelude::*, AnyElement};

use super::super::widgets;
use crate::app::Forms;
use crate::state::{AppState, Document, Screen};
use crate::theme::prybar::Tokens;

/// The open screen under its heading. The Textures view is `size_full`,
/// so it is wrapped to get the room under the heading, not the page's:
/// otherwise its actions end a heading's height below the window.
pub fn view(s: &AppState, doc: Option<&Document>, f: &Forms, t: Tokens) -> AnyElement {
    let (screen, name) = (s.screen, name(s, doc));
    let model = doc.is_some() || s.imported_shown().is_some();
    div()
        .size_full()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .items_baseline()
                .gap_3()
                .child(widgets::heading(screen.label()))
                .child(div().text_color(t.muted).child(name)),
        )
        .child(match (screen, doc) {
            (Screen::ModelPreview, _) if model => f.viewport.clone().into_any_element(),
            (Screen::TexturePreview, Some(_)) => div()
                .flex_1()
                .min_h_0()
                .child(f.textures.clone())
                .into_any_element(),
            _ => no_model(screen, t),
        })
        .into_any_element()
}

/// What is shown: the imported model when opened from there, else the
/// open file.
fn name(s: &AppState, doc: Option<&Document>) -> String {
    match doc {
        _ if s.imported_shown().is_some() => s.imported_name().unwrap_or_default().to_owned(),
        Some(d @ Document::Texture { summary, .. }) => format!("{} · {summary}", d.title()),
        Some(d) => d.title(),
        None => "No model open".into(),
    }
}

/// Nothing to draw until a model is open; says how to get one.
fn no_model(screen: Screen, t: Tokens) -> AnyElement {
    let what = match screen {
        Screen::TexturePreview => "its materials here, or a .vtf, .png or .tga to edit it",
        _ => "it in 3D here",
    };
    div()
        .debug_selector(|| "pb-no-model".into())
        .flex_1()
        .min_h_48()
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .border_1()
        .border_color(t.border)
        .bg(t.surface)
        .text_color(t.muted)
        .child(format!("Open a .mdl to see {what}."))
        .into_any_element()
}
