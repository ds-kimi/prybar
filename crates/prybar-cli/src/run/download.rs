use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::atomic::AtomicBool;

use crate::cli::DownloadArgs;
use crate::output::Output;
use prybar_service::workshop::{self, DownloadProgress, DownloadReport, ItemStatus};
use prybar_service::{tools, Result};

/// The report goes to stdout even when items failed, so the per-item
/// errors are not lost behind the exit code.
pub fn download(a: &DownloadArgs, out: &Output) -> Result<u8> {
    let app = tools::workshop_app_id(&a.game)?;
    let mut last: HashMap<u64, (&str, u64)> = HashMap::new();
    // Steam reports bytes every few milliseconds for every item in flight;
    // one line per item and tenth is enough.
    let mut progress = |p: &DownloadProgress| {
        let tenth = (p.done * 10).checked_div(p.total).unwrap_or(0);
        if last.insert(p.item_id, (p.stage, tenth)) != Some((p.stage, tenth)) {
            out.progress(&line(p, tenth));
        }
    };
    let never = AtomicBool::new(false);
    let report =
        workshop::workshop_download(app, &a.items, &a.out, a.gma, a.force, &mut progress, &never)?;
    out.emit(&report, text);
    Ok(workshop::download_exit(&report))
}

fn line(p: &DownloadProgress, tenth: u64) -> String {
    match p.stage {
        "resolving" => "resolving collections".into(),
        "downloading" => format!(
            "[{}/{}] {} {}: {}%",
            p.index + 1,
            p.count,
            p.stage,
            p.title,
            tenth * 10
        ),
        _ => format!("[{}/{}] {} {}", p.index + 1, p.count, p.stage, p.title),
    }
}

fn text(r: &DownloadReport) -> String {
    let mut s = String::new();
    for i in &r.items {
        let word = match i.status {
            ItemStatus::Ok => "ok",
            ItemStatus::Failed => "failed",
            ItemStatus::NotFound => "missing",
            ItemStatus::Cancelled => "skipped",
        };
        let what = match (&i.path, &i.error) {
            (Some(p), _) => format!("-> {}", p.display()),
            (None, e) => e.clone().unwrap_or_default(),
        };
        let _ = writeln!(s, "{word:<8}{} {} {what}", i.item_id, i.title);
        for c in &i.case_collisions {
            let _ = writeln!(s, "        warning: {c} exists in several cases");
        }
    }
    let _ = writeln!(
        s,
        "{} downloaded, {} failed into {}",
        r.downloaded,
        r.failed,
        r.out.display()
    );
    s
}
