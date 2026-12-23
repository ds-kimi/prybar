//! Import screen: a glTF or Blender file (or a folder of them), where
//! the project goes, the game, then what the import had to say beside
//! the compiled model in 3D.

mod form;
mod model;
mod options;
mod pick;
mod report;

use gpui::{div, prelude::*, px, AnyElement, Context};

use super::super::widgets;
use crate::app::{Forms, Root};
use crate::state::AppState;
use crate::theme::prybar::Tokens;

const INTRO: &str = "Turn a model made or edited in Blender into a Source model: a QC project, \
     and the compiled model in your game. Drop a .glb, .gltf, .blend or a folder here.";

pub fn view(s: &AppState, f: &Forms, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let left = div()
        .flex_1()
        .min_w_0()
        .max_w(px(640.))
        .flex()
        .flex_col()
        .gap_3()
        .child(widgets::heading("Import"))
        .child(div().text_color(t.muted).child(INTRO))
        .child(form::view(s, f, t, cx))
        .child(super::batch::view("pb-imp", &s.batch.import, t, cx))
        .child(report::view(s, t, cx));
    div()
        .flex()
        .items_start()
        .gap_4()
        .child(left)
        .children(s.imported_shown().map(|_| docked(s, f, t)))
        .into_any_element()
}

/// Fixed height, as on the Model screen: the page scrolls, and a flex
/// child of a scroll area would collapse to nothing.
fn docked(s: &AppState, f: &Forms, t: Tokens) -> impl IntoElement {
    let name = s.imported_name().unwrap_or_default().to_owned();
    div()
        .debug_selector(|| "pb-imp-3d".into())
        .flex_1()
        .min_w_64()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().text_color(t.muted).truncate().child(name))
        .child(div().h(px(520.)).flex().child(f.viewport.clone()))
}
