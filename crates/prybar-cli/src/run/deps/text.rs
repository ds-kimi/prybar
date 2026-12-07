use prybar_service::deps::{BundleReport, DepOrigin, DepsReport};
use std::fmt::Write;

pub fn deps(r: &DepsReport) -> String {
    let mut s = String::new();
    for d in &r.files {
        let origin = match d.origin {
            DepOrigin::Missing => "MISSING".to_owned(),
            o => format!("{o:?}").to_lowercase(),
        };
        let _ = writeln!(s, "{origin:<10} {}", d.path);
    }
    let _ = writeln!(s, "{} files, {} missing", r.files.len(), r.missing.len());
    for f in &r.failures {
        let _ = writeln!(s, "fail {}: {}", f.input, f.error);
    }
    for n in &r.notes {
        let _ = writeln!(s, "note: {n}");
    }
    s
}

pub fn bundle(r: &BundleReport) -> String {
    let mut s = format!("ok   {} ({} files)\n", r.out.display(), r.files.len());
    for m in &r.missing {
        let _ = writeln!(s, "     missing: {m}");
    }
    for k in &r.skipped {
        let _ = writeln!(s, "     skipped: {} ({})", k.path, k.reason);
    }
    for f in &r.failures {
        let _ = writeln!(s, "fail {}: {}", f.input, f.error);
    }
    s
}
