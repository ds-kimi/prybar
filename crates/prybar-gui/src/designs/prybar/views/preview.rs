//! 3D and texture previews of the open model.

use std::path::PathBuf;

use gpui::{div, prelude::*, AnyElement};

use super::super::widgets;
use crate::app::Forms;
use crate::state::{AppState, Document, Screen};
use crate::theme::prybar::Tokens;

/// The open screen under its heading. The Textures view is `size_full`,
/// so it is wrapped to get the room under the heading, not the page's:
/// otherwise its actions end a heading's height below the window.
pub fn view(screen: Screen, doc: Option<&Document>, f: &Forms, t: Tokens) -> AnyElement {
    let name = match doc {
        Some(d @ Document::Texture { summary, .. }) => format!("{} · {summary}", d.title()),
        Some(d) => d.title(),
        None => "No model open".into(),
    };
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
            (Screen::ModelPreview, Some(_)) => f.viewport.clone().into_any_element(),
            (Screen::TexturePreview, Some(_)) => div()
                .flex_1()
                .min_h_0()
                .child(f.textures.clone())
                .into_any_element(),
            _ => no_model(screen, t),
        })
        .into_any_element()
}

/// The model the 3D view should show, once a screen with it is open:
/// the GPU only starts for people who look at a model.
pub fn wanted(s: &AppState) -> Option<PathBuf> {
    let screens = [
        Screen::Inspector,
        Screen::ModelPreview,
        Screen::TexturePreview,
    ];
    screens
        .contains(&s.screen)
        .then(|| super::pick(s, super::MODEL))
        .flatten()
        .map(|d| d.path().to_owned())
}

/// The model or lone texture the texture screen should show, once it is
/// open: opening every game VPK is only worth it for people who look.
pub fn wanted_textures(s: &AppState) -> Option<PathBuf> {
    (s.screen == Screen::TexturePreview)
        .then(|| super::pick(s, super::TEXTURED))
        .flatten()
        .map(|d| d.path().to_owned())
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
