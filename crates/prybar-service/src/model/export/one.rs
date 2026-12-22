use super::jobs::Job;
use super::{save, ExportOptions, ExportedModel};
use crate::model::batch::{failure, CANCELLED};
use crate::model::include::{merge, Included};
use crate::model::{load, Failure, IncludedFile};
use crate::source::{Batch, Origin};
use crate::texture::{GltfTextures, Sources};
use std::path::PathBuf;
use std::sync::atomic::Ordering;

/// Where textures are searched for `stem`: the model's own tree or
/// package first, then the configured games.
fn sources(
    origin: Origin,
    batch: &Batch,
    stem: &str,
    opts: &ExportOptions,
    games: &Sources,
) -> Sources {
    let arg = match (origin, &batch.package) {
        (Origin::Package(p), _) | (_, Some(p)) => format!("{}:{stem}.mdl", p.path().display()),
        _ => format!("{stem}.mdl"),
    };
    Sources::with_model(&arg, games).with_override(opts.with.as_deref())
}

pub fn run(
    origin: Origin,
    batch: &Batch,
    job: &Job,
    opts: &ExportOptions,
    games: &Sources,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<ExportedModel, Failure> {
    let input = format!("{}.mdl", job.stem);
    if let Some(f) = cancel_failure(opts, &input) {
        return Err(f);
    }
    progress(&input);
    convert(origin, batch, job, opts, games)
        .map(|(file, bytes, included, notes)| ExportedModel {
            input: input.clone(),
            file,
            bytes,
            included,
            notes,
        })
        .map_err(|e| failure(&input, &e))
}

/// The failure of a model skipped by a cancel, if one was asked for.
fn cancel_failure(opts: &ExportOptions, input: &str) -> Option<Failure> {
    let asked = opts.cancel.as_ref()?.load(Ordering::Relaxed);
    asked.then(|| Failure {
        input: input.to_owned(),
        error: CANCELLED.to_owned(),
        code: crate::ExitCode::Partial as u8,
    })
}

type Converted = (PathBuf, u64, Vec<IncludedFile>, Vec<String>);

fn convert(
    origin: Origin,
    batch: &Batch,
    job: &Job,
    opts: &ExportOptions,
    games: &Sources,
) -> crate::Result<Converted> {
    let mut ir = load(origin, &job.stem)?;
    let sources = sources(origin, batch, &job.stem, opts, games);
    let inc = match opts.no_includes || opts.gltf.no_animations {
        true => Included::default(),
        false => merge(&mut ir, &sources),
    };
    let counts = inc.files.iter().map(|f| (f.path.clone(), f.sequences));
    let gltf = prybar_gltf::Options {
        included: counts.collect(),
        ..opts.gltf.clone()
    };
    let doc = prybar_gltf::export_with(&ir, &gltf, &mut GltfTextures { sources: &sources });
    let name = job.stem.rsplit(['/', '\\']).next().unwrap_or(&job.stem);
    let (file, bytes) = save::write(&doc, &job.dir, name, opts.format)?;
    let mut notes = ir.notes;
    notes.extend(inc.notes);
    notes.extend(doc.notes);
    Ok((file, bytes, inc.files, notes))
}
