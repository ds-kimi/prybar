//! The render panel: one button, the picture, and what it is missing.

use gpui::{div, img, prelude::*, px, AnyElement, Context};

use super::super::super::widgets::{self, Kind, Tipped as _};
use super::{missing_list, run_button, toggle};
use crate::app::Root;
use crate::state::export::{Shot, RENDER};
use crate::state::AppState;
use crate::theme::prybar::Tokens;

pub fn view(s: &AppState, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let sheet = toggle(
        "pb-exp-sheet",
        "Four views on one image",
        s.export.sheet,
        "Draw the front, side, back and a three-quarter view as one contact sheet",
        |s| s.export.sheet = !s.export.sheet,
        t,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(widgets::section("Render PNG", t))
        .child(sheet)
        .child(div().flex().child(action(s, t, cx)))
        .children(s.export.shot.as_ref().map(|shot| result(shot, t, cx)))
        .into_any_element()
}

fn action(s: &AppState, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let busy = s.is_running(RENDER);
    let ready = s.model_arg().is_some() && !busy;
    let label = if busy { "Rendering…" } else { "Render PNG" };
    let tip = "Draw the open model with its textures; no window or graphics card needed";
    run_button("pb-render", label, ready, t)
        .tip(tip, t)
        .when(ready, |el| {
            el.on_click(cx.listener(|this, _, _, cx| {
                let out = this.forms.export_out.read(cx).text().trim().into();
                this.state.update(cx, |s, cx| s.render_selected(out, cx))
            }))
        })
        .into_any_element()
}

/// The picture, then the materials drawn as the pink and black checker.
fn result(shot: &Shot, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let file = shot.file.clone();
    let open = widgets::button("pb-render-open", "Open image", Kind::Secondary, true, t)
        .tip("Open the PNG in the default viewer", t)
        .on_click(cx.listener(move |_, _, _, cx| cx.open_with_system(&file)));
    div()
        .debug_selector(|| "pb-render-result".into())
        .flex()
        .flex_col()
        .gap_2()
        .child(picture(shot, t))
        .child(missing_list(&shot.missing, t))
        .child(open)
        .into_any_element()
}

fn picture(shot: &Shot, t: Tokens) -> AnyElement {
    let side = px(420.);
    let image = img(shot.image.clone()).w(side).h(side).rounded_md();
    let caption = format!(
        "{} triangles, saved to {}",
        shot.triangles,
        shot.file.display()
    );
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(image.debug_selector(|| "pb-render-image".into()))
        .child(div().text_color(t.muted).child(caption))
        .into_any_element()
}
