use crate::cli::FindArgs;
use crate::output::Output;
use prybar_service::find::{self, FindReport, FindRequest};
use prybar_service::Result;
use std::fmt::Write;

pub fn find(a: &FindArgs, out: &Output) -> Result<u8> {
    out.progress(&format!("searching {}", a.game));
    let report = find::find(&FindRequest {
        game: a.game.clone(),
        query: a.query.clone(),
        ext: a.ext.clone(),
        limit: a.limit,
    })?;
    out.emit(&report, text);
    Ok(0)
}

fn text(r: &FindReport) -> String {
    let mut s = String::new();
    for h in &r.hits {
        let _ = writeln!(
            s,
            "{:>12}  {:<12}  {}",
            h.size,
            h.origin.name(),
            h.reference
        );
    }
    let more = if r.truncated { " (truncated)" } else { "" };
    let places: usize = r.searched.values().sum();
    let skipped = r.skipped.len();
    let _ = writeln!(
        s,
        "{} files in {places} places{more}, {skipped} skipped",
        r.total
    );
    s
}
