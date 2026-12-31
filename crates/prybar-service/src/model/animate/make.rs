use super::read::{frames, spec};
use super::{AnimateOptions, Animated, SequenceMade};
use crate::import::{compile_one, deliver};
use crate::model::export::write_gltf;
use crate::model::render::games;
use crate::model::{model_files, open, ExportFormat};
use crate::texture::{GltfTextures, Sources};
use crate::{Result, ServiceError};
use prybar_mdl::ModelIr;
use std::path::Path;

/// Makes the animation the spec file `path` describes and writes the model
/// with it as a studiomdl project. A failed compile is no failure of the
/// call: see `compile` of the project.
pub fn make(path: &Path, o: &AnimateOptions, progress: &(dyn Fn(&str) + Sync)) -> Result<Animated> {
    let out = match (&o.out, o.check) {
        (_, true) => None,
        (Some(out), _) => Some(out),
        (None, _) => {
            return Err(ServiceError::Usage(
                "an output folder is needed unless only checking".into(),
            ))
        }
    };
    let spec = spec(path)?;
    let mut ir = open(&o.like)?;
    let bad = |e| ServiceError::invalid(path.display(), e);
    let baked = frames(&ir, &o.like, &spec).map_err(bad)?;
    let done = prybar_anim::deliver(&mut ir, &spec, &baked).map_err(bad)?;
    let mut made = Animated {
        qc_lines: lines(&ir, &done.name),
        sequence: SequenceMade::new(&baked, done.name, done.replaced),
        warnings: baked.warnings.into_iter().chain(done.warnings).collect(),
        project: None,
        glb: None,
    };
    let Some(out) = out else { return Ok(made) };
    write(ir, (path, out), o, &mut made, progress)?;
    Ok(made)
}

fn write(
    ir: ModelIr,
    (path, out): (&Path, &Path),
    o: &AnimateOptions,
    made: &mut Animated,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<()> {
    let name = o.like.rsplit(['/', '\\', ':']).next().unwrap_or(&o.like);
    let name = name.rsplit_once('.').map_or(name, |n| n.0);
    let unsafe_name = || ServiceError::invalid(&o.like, "unsafe model name");
    let dir = prybar_io::safe_join(out, name).ok_or_else(unsafe_name)?;
    let glb = o.glb.then(|| glb(&ir, &o.like));
    let mut project = deliver(ir, (&path.display().to_string(), &dir), o.overwrite)?;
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

/// The block of the sequence in the QC that will be written, after that of
/// its animation, which its second line names.
fn lines(ir: &ModelIr, name: &str) -> Vec<String> {
    let files = model_files(ir, false);
    let qc = files.iter().find(|f| f.0.to_lowercase().ends_with(".qc"));
    let text = qc
        .map(|q| String::from_utf8_lossy(&q.1))
        .unwrap_or_default();
    let block = |kind: &str, name: &str| -> Vec<String> {
        let named = |l: &&str| l.starts_with(kind) && l.split('"').nth(1) == Some(name);
        let from = text.lines().skip_while(|l| !named(l));
        let all = from
            .clone()
            .take_while(|l| *l != "}")
            .chain(from.clone().find(|l| *l == "}"));
        all.map(str::to_owned).collect()
    };
    let sequence = block("$sequence ", name);
    let plays = sequence.get(1).and_then(|l| l.split('"').nth(1));
    let mut out = plays.map_or(Vec::new(), |a| block("$animation ", a));
    out.extend(sequence);
    out
}
