use super::{ExportOptions, ExportReport};
use crate::model::batch::{key, place, Placed};
use crate::source::{Batch, Origin};
use std::collections::HashSet;
use std::path::PathBuf;

pub struct Job {
    pub stem: String,
    pub dir: PathBuf,
}

/// One job per model of the batch that this run has not seen yet; a
/// model named twice is a warning so the caller knows it was skipped.
pub fn jobs(
    batch: &Batch,
    opts: &ExportOptions,
    placed: &mut Placed,
    done: &mut HashSet<String>,
    report: &mut ExportReport,
) -> Vec<Job> {
    let origin = batch.package.as_ref().map_or(Origin::Disk, Origin::Package);
    let mut jobs = Vec::new();
    for stem in &batch.stems {
        if !done.insert(key(origin, stem)) {
            let w = format!("{stem}.mdl: already exported in this run, skipped");
            report.warnings.push(w);
            continue;
        }
        let name = stem.rsplit(['/', '\\']).next().unwrap_or(stem);
        let at = (batch.root.as_str(), stem.as_str(), name);
        let dir = place(&opts.out, opts.flat, at, placed);
        jobs.push(Job {
            stem: stem.clone(),
            dir,
        });
    }
    jobs
}
