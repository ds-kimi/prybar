//! The lists of a model's card, what needs a look first.

use gpui::AnyElement;
use prybar_service::import::{ImportedModel, Status};
use prybar_tools::compile::LogLine;

use super::super::report::lines;
use crate::theme::prybar::Tokens;

pub fn view(m: &ImportedModel, t: Tokens) -> Vec<AnyElement> {
    let c = m.compile.as_ref();
    let errors = c.map(|c| log(&c.item.errors)).unwrap_or_default();
    let warned = c.map(|c| log(&c.item.warnings)).unwrap_or_default();
    let absent = c.map(|c| c.missing.clone()).unwrap_or_default();
    let (kept, nobody) = (materials(m, Status::Kept), materials(m, Status::Missing));
    let kept_title = "Materials kept as they are, changes to them not used";
    let all = [
        ("pb-imp-errors", "studiomdl errors", &errors, t.danger),
        ("pb-imp-nomats", "Materials not found", &nobody, t.danger),
        (
            "pb-imp-absent",
            "Files missing in the game",
            &absent,
            t.danger,
        ),
        ("pb-imp-warnings", "Warnings", &m.warnings, t.rust),
        ("pb-imp-said", "studiomdl warnings", &warned, t.rust),
        ("pb-imp-fixes", "Changed to fit Source", &m.fixes, t.text),
        ("pb-imp-kept", kept_title, &kept, t.muted),
        ("pb-imp-notes", "Notes", &m.notes, t.muted),
    ];
    all.into_iter()
        .filter_map(|(id, title, list, color)| lines(id, title, list, color, t))
        .collect()
}

fn log(lines: &[LogLine]) -> Vec<String> {
    lines.iter().map(|l| l.text.clone()).collect()
}

/// The materials of one status, with the place a kept one is in.
fn materials(m: &ImportedModel, status: Status) -> Vec<String> {
    let these = m.materials.iter().filter(|k| k.status == status);
    let named = these.map(|k| match &k.location {
        Some(place) => format!("{} (in {place})", k.name),
        None => k.name.clone(),
    });
    named.collect()
}
