//! The frame: one horizontal top bar holding the logo, the screens,
//! job status, the update button, the theme toggle and settings; toasts and the command
//! palette float above.

mod account;
mod brand;
pub mod palette;
mod status;
pub mod toasts;
mod update;

use gpui::{div, prelude::*, AnyElement, Context};

use super::widgets;
use super::widgets::Tipped as _;
use crate::app::Root;
use crate::state::{AppState, Screen};
use crate::theme::prybar::Tokens;

/// Screens in the bar, in work order. Settings sits apart on the right;
/// the two previews are reached from the model screen and the palette.
const MAIN: [Screen; 9] = [
    Screen::Home,
    Screen::Inspector,
    Screen::Package,
    Screen::Decompile,
    Screen::Export,
    Screen::Import,
    Screen::Compile,
    Screen::Publish,
    Screen::Download,
];

pub fn bar(s: &AppState, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let items = MAIN.into_iter().map(|screen| nav(screen, s, t, cx));
    div()
        .id("pb-nav")
        .debug_selector(|| "pb-nav".into())
        .flex_none()
        .relative()
        .h_12()
        .px_4()
        .flex()
        .items_center()
        .gap_1()
        .bg(t.surface)
        .border_b_1()
        .border_color(t.border)
        .child(brand::logo(t, cx))
        .child(screens(items.collect()))
        .children(status::job(s, t))
        .children(update::button(s, t, cx))
        .child(account::badge(s, t, cx))
        .child(brand::theme_toggle(s.light, t, cx))
        .child(nav(Screen::Settings, s, t, cx))
        .children(status::sweep(s, t))
        .into_any_element()
}

/// The screens take the room the right side leaves, and scroll when it
/// is short: a narrow window must not push Settings out. Full height, so
/// the line under the current one is not cut.
fn screens(items: Vec<AnyElement>) -> impl IntoElement {
    div()
        .id("pb-nav-screens")
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_x_scroll()
        .flex()
        .items_center()
        .children(items)
}

fn nav(screen: Screen, s: &AppState, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let label = screen.label();
    widgets::nav_item(label, label, screen == s.screen, t)
        .debug_selector(move || format!("nav-{}", label.to_lowercase()))
        .tip(about(screen), t)
        .on_click(
            cx.listener(move |this, _, _, cx| {
                this.state.update(cx, |s, cx| s.navigate(screen, cx))
            }),
        )
        .into_any_element()
}

/// One line on what each screen is for.
fn about(screen: Screen) -> &'static str {
    match screen {
        Screen::Home => "Open a file, drop one on the window, or pick a recent one",
        Screen::Inspector => {
            "Everything inside the open model: bones, meshes, sequences, materials"
        }
        Screen::Package => "Browse and extract the files of a VPK or GMA",
        Screen::Decompile => "Turn the model back into QC and SMD files",
        Screen::Export => {
            "Export a model to glTF, render it to a PNG, list and bundle what it needs"
        }
        Screen::Import => "Turn a glTF or Blender file into a Source model",
        Screen::Compile => "Build a model from a QC file with the game's studiomdl",
        Screen::Publish => "Upload an addon to the Steam Workshop or update one",
        Screen::Download => "Download Workshop items and whole collections into a folder",
        Screen::Settings => "Games, theme, updates and privacy",
        _ => "Go to this screen",
    }
}
