use super::boned::{count, open_with};
use super::lines;
use super::lua;
use super::made::problems;
use super::shared::Shared;
use super::{AnimateOptions, Animated, SequenceMade, SpecInput};
use crate::import::{compile_one, deliver};
use crate::model::export::write_gltf;
use crate::model::render::games;
use crate::model::ExportFormat;
use crate::texture::{GltfTextures, Sources};
use crate::{Result, ServiceError};
use prybar_anim::{Known, Spec};
use prybar_mdl::ModelIr;
use std::path::Path;

/// Adds the bones asked for, makes the animations the specs describe, one
/// after the other, and writes the model with all of them as a studiomdl project. A failed
/// compile is no failure of the call: see `compile` of the project.
pub fn make(
    specs: &[SpecInput],
    o: &AnimateOptions,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<Animated> {
    if (specs.is_empty() && o.bones.is_none()) || (o.out.is_none() && !o.check) {
        let why = "give a spec or bones, and an output folder unless only checking";
        return Err(ServiceError::Usage(why.into()));
    }
    let (mut ir, bones) = open_with(&o.like, o.bones.as_ref())?;
    let notes = ir.notes.clone();
    let mut made = Animated {
        sequences: add(&mut ir, (&o.like, count(&bones)), specs)?,
        bones,
        notes,
        ..Animated::default()
    };
    made.problems = problems(&made.sequences);
    let qc = lines::qc(&ir);
    for s in &mut made.sequences {
        s.qc_lines = lines::of(&qc, &s.name);
    }
    if let Some(out) = o.out.as_deref().filter(|_| !o.check) {
        let input = o.bones.iter().chain(specs);
        let input: Vec<String> = input.map(SpecInput::label).collect();
        write(ir, (&input.join(", "), out), o, &mut made, progress)?;
    }
    Ok(made)
}

/// Every spec in `ir`, the model `like` with so many bones added.
pub fn add(
    ir: &mut ModelIr,
    like: (&str, usize),
    specs: &[SpecInput],
) -> Result<Vec<SequenceMade>> {
    let read: Vec<Spec> = specs.iter().map(SpecInput::read).collect::<Result<_>>()?;
    let mut shared = Shared::new(ir, like);
    let known = shared.whole(ir);
    let known = Known::new(&known);
    let one = |(input, spec): (&SpecInput, &Spec)| {
        let done = shared.add(ir, spec);
        let (baked, done) = done.map_err(|e| ServiceError::invalid(input.label(), e))?;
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
    let played = o.lua.then(|| ir.clone());
    let mut project = deliver(ir, (input, &dir), o.overwrite)?;
    if let Some(doc) = glb {
        made.glb = Some(write_gltf(&doc, &dir, name, ExportFormat::Glb)?.0);
    }
    if let Some(ir) = played {
        let names: Vec<&str> = made.sequences.iter().map(|s| s.name.as_str()).collect();
        made.lua = lua::write(&ir, &names, (&dir, o.overwrite), &mut project.warnings)?;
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
