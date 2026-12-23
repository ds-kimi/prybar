//! The model's name, and what can be opened from its card.

use std::path::PathBuf;

use gpui::{div, prelude::*, AnyElement, Context};
use prybar_service::import::ImportedModel;

use super::super::super::super::widgets::{self, Kind, Tipped as _};
use crate::app::Root;
use crate::state::import::showable;
use crate::state::AppState;
use crate::theme::prybar::Tokens;

pub fn view(
    ix: usize,
    m: &ImportedModel,
    s: &AppState,
    t: Tokens,
    cx: &Context<Root>,
) -> impl IntoElement {
    let report = s.import.report.as_ref();
    let has_3d = report.is_some_and(|r| showable(r, ix).is_some());
    let other = has_3d && s.import.shown != ix;
    let log = m.compile.as_ref().and_then(|c| c.log.clone());
    let (dir, id) = (m.out_dir.clone(), ("pb-imp-open", ix));
    let tip = format!("Show {} in the file manager", dir.display());
    let folder = open(id, "Open folder", tip, dir, t, cx);
    let name = div().flex_1().min_w_0().truncate();
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(name.child(m.modelname.clone()))
        .children(other.then(|| show(ix, t, cx)))
        .children(log.map(|l| {
            let tip = "Everything studiomdl printed".to_owned();
            open(("pb-imp-log", ix), "Open log", tip, l, t, cx)
        }))
        .child(folder)
}

fn show(ix: usize, t: Tokens, cx: &Context<Root>) -> AnyElement {
    widgets::button(("pb-imp-show", ix), "Show in 3D", Kind::Secondary, true, t)
        .debug_selector(move || format!("pb-imp-show-{ix}"))
        .tip("Show this model in the 3D view", t)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.state.update(cx, |s, cx| {
                s.import.shown = ix;
                cx.notify();
            })
        }))
        .into_any_element()
}

fn open(
    (id, ix): (&'static str, usize),
    label: &'static str,
    tip: String,
    path: PathBuf,
    t: Tokens,
    cx: &Context<Root>,
) -> AnyElement {
    widgets::button((id, ix), label, Kind::Secondary, true, t)
        .debug_selector(move || format!("{id}-{ix}"))
        .tip(tip, t)
        .on_click(cx.listener(move |_, _, _, cx| cx.open_with_system(&path)))
        .into_any_element()
}
