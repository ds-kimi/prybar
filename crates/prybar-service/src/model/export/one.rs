use super::jobs::Job;
use super::{save, ExportOptions, ExportedModel};
use crate::model::batch::{cancelled, failure};
use crate::model::include::{merge, Included};
use crate::model::{load, Failure, IncludedFile};
use crate::source::{Batch, Origin};
use crate::texture::{GltfTextures, Sources};
use std::path::PathBuf;

/// Where every model of `batch` is searched for textures: its package,
/// which is costly to open and so opened once, then the configured games.
pub fn shared(batch: &Batch, games: &Sources) -> Sources {
    let own = batch.package.as_ref();
    let own = own.map(|p| format!("{}:", p.path().display()));
    own.map_or_else(|| games.clone(), |arg| Sources::with_model(&arg, games))
}

/// `shared` for `stem`, below its own tree when it is on disk.
fn sources(origin: Origin, stem: &str, opts: &ExportOptions, shared: &Sources) -> Sources {
    let sources = match origin {
        Origin::Package(_) => shared.clone(),
        Origin::Disk => Sources::with_model(&format!("{stem}.mdl"), shared),
    };
    sources.with_override(opts.with.as_deref())
}

pub fn run(
    origin: Origin,
    shared: &Sources,
    job: &Job,
    opts: &ExportOptions,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<ExportedModel, Failure> {
    let input = format!("{}.mdl", job.stem);
    if let Some(f) = cancelled(opts.cancel.as_ref(), &input) {
        return Err(f);
    }
    progress(&input);
    convert(origin, shared, job, opts)
        .map(|(file, bytes, included, notes)| ExportedModel {
            input: input.clone(),
            file,
            bytes,
            included,
            notes,
        })
        .map_err(|e| failure(&input, &e))
}

type Converted = (PathBuf, u64, Vec<IncludedFile>, Vec<String>);

fn convert(
    origin: Origin,
    shared: &Sources,
    job: &Job,
    opts: &ExportOptions,
) -> crate::Result<Converted> {
    let mut ir = load(origin, &job.stem)?;
    let sources = sources(origin, &job.stem, opts, shared);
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
