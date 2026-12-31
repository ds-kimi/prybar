use prybar_service::model::{Animated, SequenceMade};
use std::fmt::Write;

pub fn text(m: &Animated) -> String {
    let mut s = m
        .bones
        .as_ref()
        .map(super::bones::added)
        .unwrap_or_default();
    for q in &m.sequences {
        sequence(&mut s, q);
    }
    let project = m.project.as_ref();
    // Those of the project hold the model's, and more.
    for n in project.map_or(&m.notes, |p| &p.notes) {
        let _ = writeln!(s, "     note: {n}");
    }
    for w in project.iter().flat_map(|p| &p.warnings) {
        let _ = writeln!(s, "     warn: {w}");
    }
    for file in project.iter().map(|p| &p.qc).chain(&m.glb).chain(&m.lua) {
        let _ = writeln!(s, "     wrote {}", file.display());
    }
    if let Some(c) = project.and_then(|p| p.compile.as_ref()) {
        crate::run::import::compiled(&mut s, c);
    }
    s
}

fn sequence(s: &mut String, q: &SequenceMade) {
    let how = if q.replaced { "replaced" } else { "added" };
    let (name, long, frames, fps) = (&q.name, q.seconds, q.frames, q.fps);
    let _ = writeln!(
        s,
        "ok   {how} {name}: {long} s, {frames} frames at {fps} fps"
    );
    s.push_str(&notes(q));
    s.push_str(&super::look::findings(&q.checks));
    for l in &q.qc_lines {
        let _ = writeln!(s, "     {l}");
    }
}

/// How a motion file went on the model.
pub fn motion(q: &SequenceMade) -> String {
    let mut s = String::new();
    if let Some(m) = &q.source {
        let (bones, far, fast) = (m.bones.len(), m.travel, m.speed);
        let _ = writeln!(
            s,
            "     motion: {bones} bones follow it; it goes {far} units over the ground, {fast} a second"
        );
        for (what, names) in [("still", &m.still), ("unused joints", &m.unused)] {
            if !names.is_empty() {
                let _ = writeln!(s, "     {what}: {}", names.join(", "));
            }
        }
    }
    s
}

/// The same, and the warnings.
pub fn notes(q: &SequenceMade) -> String {
    let warn = |w: &String| format!("     warn: {w}\n");
    motion(q) + &q.warnings.iter().map(warn).collect::<String>()
}
