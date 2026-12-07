//! The dependency panel: the files a model needs and where each was
//! found, then Bundle to a folder, GMA or VPK.

mod list;

use gpui::{div, prelude::*, AnyElement, Context};
use prybar_service::deps::BundleReport;

use super::super::super::widgets::{self, Kind, Tipped as _};
use super::{run_button, toggle};
use crate::app::{Forms, Root};
use crate::state::export::{BUNDLE, DEPS};
use crate::state::AppState;
use crate::theme::prybar::Tokens;

pub fn view(s: &AppState, f: &Forms, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let skip = toggle(
        "pb-dep-skip",
        "Leave out files the game ships",
        s.export.skip_game,
        "Do not bundle files found in a game folder or its VPKs; players already have them",
        |s| s.export.skip_game = !s.export.skip_game,
        t,
        cx,
    );
    let target = widgets::field("Bundle to a folder, .gma or .vpk", &f.bundle_out, t);
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(widgets::section("Dependencies", t))
        .child(skip)
        .child(target)
        .child(buttons(s, t, cx))
        .children(s.export.bundled.as_ref().map(|b| bundled(b, t)))
        .children(s.export.deps.as_ref().map(|d| list::view(d, t)))
        .into_any_element()
}

fn buttons(s: &AppState, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let ready = s.input_arg().is_some();
    let busy = s.is_running(DEPS);
    let label = if busy {
        "Listing…"
    } else {
        "List dependencies"
    };
    let tip = "Find every material, texture, companion and sound the model needs";
    let find = run_button("pb-deps", label, ready && !busy, t)
        .tip(tip, t)
        .when(ready, |el| {
            el.on_click(
                cx.listener(|this, _, _, cx| this.state.update(cx, |s, cx| s.find_deps(cx))),
            )
        });
    div()
        .flex()
        .gap_2()
        .child(find)
        .child(bundle_button(ready && !s.is_running(BUNDLE), t, cx))
        .into_any_element()
}

fn bundle_button(ok: bool, t: Tokens, cx: &Context<Root>) -> AnyElement {
    let tip = "Copy exactly these files to the target, or pack them as a GMA or VPK";
    widgets::button("pb-bundle", "Bundle…", Kind::Secondary, ok, t)
        .debug_selector(|| "pb-bundle".into())
        .tip(tip, t)
        .when(ok, |el| {
            el.on_click(cx.listener(|this, _, _, cx| {
                let out = this.forms.bundle_out.read(cx).text().trim().into();
                this.state.update(cx, |s, cx| s.bundle_selected(out, cx))
            }))
        })
        .into_any_element()
}

fn bundled(b: &BundleReport, t: Tokens) -> AnyElement {
    let miss = b.missing.len();
    let mut text = format!("Bundled {} files to {}", b.files.len(), b.out.display());
    if miss > 0 {
        text.push_str(&format!("; {miss} missing"));
    }
    let color = if miss == 0 { t.success } else { t.danger };
    div()
        .debug_selector(|| "pb-bundled".into())
        .text_color(color)
        .child(text)
        .into_any_element()
}
