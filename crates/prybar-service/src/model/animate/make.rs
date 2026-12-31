use super::lines;
use super::read::{spec, Shared};
use super::{AnimateOptions, Animated, SequenceMade};
use crate::import::{compile_one, deliver};
use crate::model::export::write_gltf;
use crate::model::render::games;
use crate::model::{open, ExportFormat};
use crate::texture::{GltfTextures, Sources};
use crate::{Result, ServiceError};
use prybar_anim::{Known, Spec};
use prybar_mdl::ModelIr;
use std::path::{Path, PathBuf};

/// Makes the animations the spec files describe, one after the other, and
/// writes the model with all of them as a studiomdl project. A failed
/// compile is no failure of the call: see `compile` of the project.
pub fn make(
    specs: &[PathBuf],
    o: &AnimateOptions,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<Animated> {
    if specs.is_empty() || (o.out.is_none() && !o.check) {
        let why = "give a spec, and an output folder unless only checking";
        return Err(ServiceError::Usage(why.into()));
    }
    let mut ir = open(&o.like)?;
    let notes = ir.notes.clone();
    let mut made = Animated {
        sequences: add(&mut ir, &o.like, specs)?,
        notes,
        project: None,
        glb: None,
    };
    let qc = lines::qc(&ir);
    for s in &mut made.sequences {
        s.qc_lines = lines::of(&qc, &s.name);
    }
    if let Some(out) = o.out.as_deref().filter(|_| !o.check) {
        let input: Vec<String> = specs.iter().map(|p| p.display().to_string()).collect();
        write(ir, (&input.join(", "), out), o, &mut made, progress)?;
    }
    Ok(made)
}

/// Every spec in `ir`, the model `like`.
fn add(ir: &mut ModelIr, like: &str, specs: &[PathBuf]) -> Result<Vec<SequenceMade>> {
    let read: Vec<Spec> = specs.iter().map(|p| spec(p)).collect::<Result<_>>()?;
    let shared = Shared::new(ir, like, &read);
    let known = shared.all.as_ref().unwrap_or(ir).clone();
    let known = Known::new(&known);
    let one = |(path, spec): (&PathBuf, &Spec)| {
        let done = shared.add(ir, spec);
        let (baked, done) = done.map_err(|e| ServiceError::invalid(path.display(), e))?;
        Ok(SequenceMade::new(&known, baked, done))
    };
    specs.iter().zip(&read).map(one).collect()
}

fn write(
    ir: ModelIr,
    (input, out): (&str, &Path),
    o: &AnimateOptions,
    made: &mut Animated,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<()> {
    let name = o.like.rsplit(['/', '\\', ':']).next().unwrap_or(&o.like);
    let name = name.rsplit_once('.').map_or(name, |n| n.0);
    let unsafe_name = || ServiceError::invalid(&o.like, "unsafe model name");
    let dir = prybar_io::safe_join(out, name).ok_or_else(unsafe_name)?;
    if !o.overwrite {
        lines::keeps(&dir, &ir)?;
    }
    let glb = o.glb.then(|| glb(&ir, &o.like));
    let mut project = deliver(ir, (input, &dir), o.overwrite)?;
    if let Some(doc) = glb {
        made.glb = Some(write_gltf(&doc, &dir, name, ExportFormat::Glb)?.0);
    }
    if let Some(game) = &o.game {
        compile_one(game, &mut project, progress);
    }
    made.project = Some(project);
    Ok(())
}

fn glb(ir: &ModelIr, like: &str) -> prybar_gltf::Document {
    let sources = Sources::for_model(like, &games());
    let mut textures = GltfTextures { sources: &sources };
    prybar_gltf::export_with(ir, &prybar_gltf::Options::default(), &mut textures)
}
