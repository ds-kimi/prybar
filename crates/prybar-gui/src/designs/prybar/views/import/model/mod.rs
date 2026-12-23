//! One imported model: how it went, its buttons, and what to look at.

mod head;
mod lists;

use gpui::{div, prelude::*, AnyElement, Context};
use prybar_service::import::ImportedModel;
use prybar_service::tools::ItemStatus;

use crate::app::Root;
use crate::state::import::compiled;
use crate::state::AppState;
use crate::theme::prybar::Tokens;

pub fn card(
    ix: usize,
    m: &ImportedModel,
    s: &AppState,
    t: Tokens,
    cx: &Context<Root>,
) -> AnyElement {
    let limits = m.limits.iter();
    let limits = limits.map(|l| format!("{}: {} of {}", l.what, l.used, l.max));
    let limits = limits.collect::<Vec<_>>().join(" · ");
    div()
        .debug_selector(move || format!("pb-imp-model-{ix}"))
        .p_3()
        .flex()
        .flex_col()
        .gap_2()
        .rounded_lg()
        .border_1()
        .border_color(t.border)
        .bg(t.surface)
        .child(head::view(ix, m, s, t, cx))
        .child(result(m, t))
        .children(lists::view(m, t))
        .child(div().text_xs().text_color(t.muted).child(limits))
        .into_any_element()
}

/// Written, compiled, or why it did not compile.
fn result(m: &ImportedModel, t: Tokens) -> AnyElement {
    let (text, color) = match (&m.compile, compiled(m)) {
        (_, Some(mdl)) => (format!("Compiled to {}", mdl.display()), t.success),
        (None, _) => (format!("Project written: {}", m.qc.display()), t.success),
        (Some(c), _) if c.item.status == ItemStatus::Cancelled => {
            ("Project written, compile cancelled".into(), t.muted)
        }
        (Some(c), _) => {
            let why = c.item.error.as_deref().unwrap_or("studiomdl failed");
            (format!("Project written, not compiled: {why}"), t.danger)
        }
    };
    div()
        .debug_selector(|| "pb-imp-result".into())
        .text_color(color)
        .child(text)
        .into_any_element()
}
