//! What a finished import leaves on the screen.

use gpui::Context;
use prybar_service::import::{ImportReport, ImportedModel};
use prybar_service::model::CANCELLED;

use super::showable;
use crate::state::batch::{compile_state, BatchRun, ItemState};
use crate::state::{AppState, ToastKind};

pub fn imported(
    s: &mut AppState,
    result: Result<ImportReport, String>,
    cx: &mut Context<AppState>,
) {
    let report = match result {
        Ok(r) => r,
        Err(e) => {
            // Nothing ran, so no item has a state worth showing.
            s.batch.import = BatchRun::default();
            s.import.error = Some(e.clone());
            return s.toast(ToastKind::Error, e, cx);
        }
    };
    settle(&mut s.batch.import, &report);
    let (kind, text) = said(&s.batch.import, &report);
    s.import.runs += 1;
    let first = (0..report.models.len()).find(|&ix| showable(&report, ix).is_some());
    s.import.shown = first.unwrap_or(0);
    s.import.report = Some(report);
    s.toast(kind, text, cx);
}

fn settle(run: &mut BatchRun, report: &ImportReport) {
    for m in &report.models {
        let compile = m.compile.as_ref();
        run.mark(
            &m.input,
            compile.map_or(ItemState::Done, |c| compile_state(&c.item)),
        );
    }
    for f in &report.failures {
        let state = match f.error.as_str() {
            CANCELLED => ItemState::Cancelled,
            e => ItemState::Failed(e.to_owned()),
        };
        run.mark(&f.input, state);
    }
    if report.models.is_empty() {
        run.out = None;
    }
}

/// The toast: a model that did not compile counts as failed.
fn said(run: &BatchRun, report: &ImportReport) -> (ToastKind, String) {
    let count = |fits: fn(&ItemState) -> bool| run.items.iter().filter(|i| fits(&i.state)).count();
    let done = count(|s| *s == ItemState::Done);
    let failed = count(|s| matches!(s, ItemState::Failed(_)));
    let cancelled = count(|s| *s == ItemState::Cancelled);
    let warned = |m: &ImportedModel| m.warnings.len();
    let warnings = report.warnings.len() + report.models.iter().map(warned).sum::<usize>();
    let mut text = format!("Imported {done} model(s)");
    for (n, what) in [
        (failed, "failed"),
        (cancelled, "cancelled"),
        (warnings, "warning(s)"),
    ] {
        if n > 0 {
            text.push_str(&format!(", {n} {what}"));
        }
    }
    let kind = if failed > 0 {
        ToastKind::Error
    } else {
        ToastKind::Info
    };
    (kind, text)
}
