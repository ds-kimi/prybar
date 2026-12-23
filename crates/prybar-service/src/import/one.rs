use super::env::Env;
use super::jobs::Job;
use super::project::{project, Project};
use super::told::told;
use super::{files, marks, write_materials, Folder, ImportOptions, ImportedModel};
use super::{Marks, MaterialsReport, Status, Target};
use crate::model::{cancelled, failure, put, Failure};
use crate::{tools, Result, ServiceError};
use prybar_import::{Import, Options};
use prybar_tools::blender;
use std::path::Path;
use std::sync::atomic::AtomicBool;

pub fn run(
    job: &Job,
    env: &Env,
    opts: &ImportOptions,
    progress: &(dyn Fn(&str) + Sync),
) -> std::result::Result<ImportedModel, Failure> {
    let input = job.file.display().to_string();
    let stopped = || cancelled(opts.cancel.as_ref(), &input);
    if let Some(f) = stopped() {
        return Err(f);
    }
    progress(&input);
    let done = read(job, env, opts).and_then(|i| write(i, job, env, opts));
    done.map_err(|e| stopped().unwrap_or_else(|| failure(&input, &e)))
}

/// The bytes of `file` as glTF, and what Blender told on the way.
fn gltf(file: &Path, env: &Env, opts: &ImportOptions) -> Result<blender::Exported> {
    let blend = file
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("blend"));
    if !blend {
        let glb = files::read(file).map_err(|e| ServiceError::invalid(file.display(), e))?;
        return Ok(blender::Exported {
            glb,
            ..blender::Exported::default()
        });
    }
    let program = blender::find().map_err(tools::tool_error)?;
    let never = AtomicBool::new(false);
    let cancel = opts.cancel.as_deref().unwrap_or(&never);
    // Another model's panic says nothing about this one.
    let _one = env.blender.lock().unwrap_or_else(|e| e.into_inner());
    blender::export_glb(&program, file, cancel).map_err(tools::tool_error)
}

fn read(job: &Job, env: &Env, opts: &ImportOptions) -> Result<(Import, Project)> {
    let made = gltf(&job.file, env, opts)?;
    let qc = env.read_qc()?;
    let options = Options {
        stem: job.stem.clone(),
        name: env.name.clone(),
        units: opts.units,
        scale: opts.scale,
        up: opts.up,
        fps: opts.fps.or(made.fps),
        rates: qc.as_ref().map(|q| q.0.rates()).unwrap_or_default(),
        like: env.like.clone(),
    };
    let mut folder = Folder(job.file.parent().unwrap_or(Path::new("")).to_path_buf());
    let import = prybar_import::import(&made.glb, &mut folder, &options);
    let mut import = import.map_err(|e| ServiceError::invalid(job.file.display(), e))?;
    import.report.notes.extend(made.notes);
    let project = project(&mut import, qc)?;
    Ok((import, project))
}

fn write(
    (mut import, project): (Import, Project),
    job: &Job,
    env: &Env,
    opts: &ImportOptions,
) -> Result<ImportedModel> {
    let marks = Marks::read(&job.dir);
    if !opts.overwrite {
        project.check(&marks)?;
    }
    let target = Target {
        out: &job.dir,
        sources: &env.sources,
        overwrite: opts.overwrite,
        marks: &marks,
    };
    let made = match opts.no_materials {
        true => MaterialsReport::default(),
        false => write_materials(&import, &target)?,
    };
    let files = put(&project.files, &job.dir, &mut import.ir.notes)?;
    let vmts = made.materials.iter();
    let vmts = vmts.filter(|m| m.status == Status::Written);
    let scripts = project.scripts().map(|f| f.0.clone());
    let written: Vec<_> = vmts.map(|m| m.vmt.clone()).chain(scripts).collect();
    let model = told(import, (made, files), job, &project.qc)?;
    marks::save(&model, &written)?;
    Ok(model)
}
