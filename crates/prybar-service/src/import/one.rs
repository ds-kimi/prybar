// limits: allow fns -- the steps of one model, in order
use super::env::Env;
use super::jobs::Job;
use super::project::{project, Project};
use super::told::told;
use super::{files, write_materials, Folder, ImportOptions, ImportedModel};
use super::{Marks, MaterialsReport, Target};
use crate::model::{cancelled, failure, Failure};
use crate::{tools, Result, ServiceError};
use prybar_export::qc::model_name;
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

pub fn is_blend(file: &Path) -> bool {
    let ext = file.extension();
    ext.is_some_and(|e| e.eq_ignore_ascii_case("blend"))
}

/// The bytes of `file` as glTF, and what Blender told on the way.
fn gltf(file: &Path, opts: &ImportOptions) -> Result<blender::Exported> {
    if !is_blend(file) {
        let glb = files::read(file).map_err(|e| ServiceError::invalid(file.display(), e))?;
        return Ok(blender::Exported {
            glb,
            ..blender::Exported::default()
        });
    }
    let program = blender::find().map_err(tools::tool_error)?;
    let never = AtomicBool::new(false);
    let cancel = opts.cancel.as_deref().unwrap_or(&never);
    blender::export_glb(&program, file, cancel).map_err(tools::tool_error)
}

fn read(job: &Job, env: &Env, opts: &ImportOptions) -> Result<(Import, Project)> {
    let made = gltf(&job.file, opts)?;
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
        included: env.included.clone(),
    };
    let mut folder = Folder(job.file.parent().unwrap_or(Path::new("")).to_path_buf());
    let import = prybar_import::import(&made.glb, &mut folder, &options);
    let mut import = import.map_err(|e| ServiceError::invalid(job.file.display(), e))?;
    import.report.notes.extend(made.notes);
    let name = model_name(&import.ir.name);
    if name != import.ir.name.replace('\\', "/") {
        let w = format!(
            "The file wants to be {:?}, outside models/: it is {name}",
            import.ir.name
        );
        import.report.warnings.push(w);
        import.ir.name = name;
    }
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
    // Checks again: textures take a while, an editor may have saved since.
    let files = project.write(&marks, (&job.dir, opts.overwrite), &mut import.ir.notes)?;
    let model = told(import, (made, files), job, &project.qc)?;
    marks.save(&model)?;
    Ok(model)
}
