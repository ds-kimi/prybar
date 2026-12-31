use prybar_service::import::{Compiled, ImportReport, ImportedModel, Status};
use prybar_service::tools::ItemStatus;
use std::fmt::Write;

pub fn text(r: &ImportReport) -> String {
    let mut s = String::new();
    for m in &r.models {
        model(&mut s, m);
    }
    for f in &r.failures {
        let _ = writeln!(s, "fail {}: {}", f.input, f.error);
    }
    for w in &r.warnings {
        let _ = writeln!(s, "warn {w}");
    }
    s
}

fn model(s: &mut String, m: &ImportedModel) {
    let qc = m.qc.display();
    let _ = writeln!(s, "ok   {} -> {qc} ({} files)", m.input, m.files);
    let said = [("warn", &m.warnings), ("fix", &m.fixes), ("note", &m.notes)];
    for (kind, lines) in said {
        for line in lines {
            let _ = writeln!(s, "     {kind}: {line}");
        }
    }
    for k in m.materials.iter().filter(|k| k.status != Status::Written) {
        let what = match k.status {
            Status::Kept => "kept as it is, edits to it are not used (--overwrite writes it)",
            _ => "missing: neither the game nor the file has it",
        };
        let _ = writeln!(s, "     material {}: {what}", k.name);
    }
    if let Some(c) = &m.compile {
        compiled(s, c);
    }
}

pub fn compiled(s: &mut String, c: &Compiled) {
    match (&c.mdl, c.item.status) {
        (Some(mdl), ItemStatus::Ok) => {
            let _ = writeln!(s, "     compiled {}", mdl.display());
        }
        _ => {
            let why = c.item.error.as_deref().unwrap_or("see below");
            let _ = writeln!(s, "     compile FAILED: {why}");
        }
    }
    for line in c.item.errors.iter().chain(&c.item.warnings) {
        let _ = writeln!(s, "     studiomdl: {}", line.text);
    }
    if let Some(log) = &c.log {
        let _ = writeln!(s, "     log: {}", log.display());
    }
    for path in &c.missing {
        let _ = writeln!(s, "     missing in game: {path}");
    }
}
