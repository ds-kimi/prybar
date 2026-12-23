//! What the last import had to say: why it could not run, the files that
//! failed, then one card per model.

use gpui::{div, prelude::*, AnyElement, Context, Rgba};
use prybar_service::import::ImportReport;
use prybar_service::model::CANCELLED;

use super::super::super::widgets;
use super::model;
use crate::app::Root;
use crate::state::AppState;
use crate::theme::prybar::Tokens;

/// Cards drawn at most; the item list above still has every file.
const MAX_CARDS: usize = 50;
/// Lines of one kind drawn at most per card.
const MAX_LINES: usize = 50;

pub fn view(s: &AppState, t: Tokens, cx: &Context<Root>) -> AnyElement {
    if let Some(why) = &s.import.error {
        let why = div().text_color(t.danger).child(why.clone());
        return why
            .debug_selector(|| "pb-imp-error".into())
            .into_any_element();
    }
    let Some(r) = &s.import.report else {
        return div().into_any_element();
    };
    let failed = failed(r);
    let failed = lines("pb-imp-failed", "Could not import", &failed, t.danger, t);
    let warned = lines("pb-imp-warned", "Warnings", &r.warnings, t.rust, t);
    let more = r.models.len().saturating_sub(MAX_CARDS);
    let cards = r.models.iter().take(MAX_CARDS).enumerate();
    div()
        .debug_selector(|| "pb-imp-report".into())
        .flex()
        .flex_col()
        .gap_3()
        .children(failed)
        .children(warned)
        .children(cards.map(|(ix, m)| model::card(ix, m, s, t, cx)))
        .when(more > 0, |el| {
            let rest = div().text_color(t.muted);
            el.child(rest.child(format!("and {more} more models")))
        })
        .into_any_element()
}

/// Each file that failed with its reason; a cancelled one is no failure.
fn failed(r: &ImportReport) -> Vec<String> {
    let failed = r.failures.iter().filter(|f| f.error != CANCELLED);
    failed
        .map(|f| format!("{}: {}", f.input, f.error))
        .collect()
}

/// A titled list, or nothing when it has no lines.
pub(super) fn lines(
    id: &'static str,
    title: &'static str,
    all: &[String],
    color: Rgba,
    t: Tokens,
) -> Option<AnyElement> {
    if all.is_empty() {
        return None;
    }
    let more = all.len().saturating_sub(MAX_LINES);
    let rows = all.iter().take(MAX_LINES);
    let list = div()
        .debug_selector(move || id.into())
        .flex()
        .flex_col()
        .gap_1()
        .child(widgets::section(title, t))
        .children(rows.map(|l| div().text_color(color).child(l.clone())))
        .when(more > 0, |el| {
            el.child(div().text_color(t.muted).child(format!("and {more} more")))
        });
    Some(list.into_any_element())
}
