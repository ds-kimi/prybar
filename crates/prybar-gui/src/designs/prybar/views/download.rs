//! Download screen: Workshop items or whole collections in, one extracted
//! folder per item out, with the item list while Steam fetches them.

use gpui::{div, prelude::*, px, AnyElement, Context};

use super::super::widgets::Tipped as _;
use super::super::widgets::{self, Kind};
use crate::app::{Forms, Root};
use crate::state::AppState;
use crate::theme::prybar::Tokens;

type Flip = fn(&mut AppState);
type Get = fn(&AppState) -> bool;

const SWITCHES: [(&str, &str, &str, Get, Flip); 2] = [
    (
        "pb-dl-gma",
        "Keep the .gma files",
        "Also save each addon's .gma next to its extracted folder",
        |s| s.batch.keep_gma,
        |s| s.batch.keep_gma = !s.batch.keep_gma,
    ),
    (
        "pb-dl-force",
        "Download again",
        "Fetch every item from Steam even when its local copy is up to date",
        |s| s.batch.force_download,
        |s| s.batch.force_download = !s.batch.force_download,
    ),
];

pub fn view(s: &AppState, f: &Forms, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let game = s.tools.steam.target().map(|g| g.name);
    let typed = !f.download.ids.read(cx).text().trim().is_empty();
    let valid =
        f.download.ids.read(cx).error().is_none() && f.download.out.read(cx).error().is_none();
    div()
        .flex()
        .flex_col()
        .gap_3()
        .max_w(px(560.))
        .child(widgets::heading("Download"))
        .child(div().text_color(t.muted).child(
            "Paste Workshop item or collection links. Collections inside collections are followed; each item gets its own new folder, nothing is overwritten.",
        ))
        .child(widgets::readonly("Game", game.unwrap_or("No Workshop game found"), t))
        .child(widgets::field("Items", &f.download.ids, t).debug_selector(|| "pb-dl-ids".into()))
        .child(widgets::field("Output folder", &f.download.out, t).debug_selector(|| "pb-dl-out".into()))
        .child(div().flex().flex_col().children(switches(s, t, cx)))
        .child(div().flex().child(run(s, game.is_some() && typed && valid, t, cx)))
        .child(super::batch::view("pb-dl", &s.batch.download, t, cx))
        .into_any_element()
}

fn switches(s: &AppState, t: Tokens, cx: &Context<Root>) -> Vec<AnyElement> {
    let row =
        |(id, label, tip, on, flip): (&'static str, &'static str, &'static str, Get, Flip)| {
            widgets::switch(id, label, on(s), t)
                .debug_selector(move || id.into())
                .tip(tip, t)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.update(cx, |s, cx| (flip(s), cx.notify()).1)
                }))
                .into_any_element()
        };
    SWITCHES.into_iter().map(row).collect()
}

/// Download, or Cancel while a run is going.
fn run(s: &AppState, ready: bool, t: Tokens, cx: &Context<Root>) -> AnyElement {
    if s.batch.download.running {
        return cancel(t, cx);
    }
    widgets::button("pb-download", "Download", Kind::Primary, ready, t)
        .debug_selector(|| "pb-download".into())
        .tip(
            "Have Steam fetch the items, then extract each one into the output folder",
            t,
        )
        .when(ready, |el| {
            el.on_click(cx.listener(|this, _, _, cx| {
                let ids = this.forms.download.ids.read(cx).text().to_owned();
                let out = this.forms.download.out.read(cx).text().trim().into();
                this.state
                    .update(cx, |s, cx| s.workshop_download(ids, out, cx))
            }))
        })
        .into_any_element()
}

fn cancel(t: Tokens, cx: &Context<Root>) -> AnyElement {
    widgets::button("pb-dl-cancel", "Cancel", Kind::Secondary, true, t)
        .debug_selector(|| "pb-dl-cancel".into())
        .tip(
            "Stop waiting for the items not finished yet; Steam may still fetch them",
            t,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            // Only this run: a decompile or compile going on elsewhere keeps running.
            let flag = this.state.read(cx).batch.download.cancel.clone();
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        }))
        .into_any_element()
}
