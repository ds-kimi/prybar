mod batch;

pub use batch::run_all;

use crate::compare::diff;
use crate::metrics::Metrics;
use crate::picture;
use crate::report::CaseResult;
use prybar_mdl::ModelIr;
use prybar_render::Options;
use prybar_scene::material::NoTextures;
use prybar_service::model::{load, write_model};
use prybar_service::package::Package;
use prybar_service::source::Origin;
use std::path::Path;

pub struct Tools<'a> {
    pub studiomdl: &'a Path,
    pub gameinfo: &'a Path,
}

/// Decompile, rebuild in a private game dir, re-parse, compare. Each
/// case owns its temp dir so cases can run in parallel.
pub fn run(pkg: &Package, stem: &str, tools: &Tools) -> CaseResult {
    let ended = |stage, diffs| CaseResult {
        model: stem.to_owned(),
        stage,
        diffs,
        facts: Vec::new(),
    };
    let fail = |stage, why| ended(stage, vec![why]);
    let mut ir = match load(Origin::Package(pkg), stem) {
        Ok(ir) => ir,
        Err(e) => return fail("parse", e.to_string()),
    };
    let (original, shipped) = (Metrics::of(&ir), draw(&ir));
    let tmp = match tempfile::tempdir() {
        Ok(t) => t,
        Err(e) => return fail("io", e.to_string()),
    };
    let back = match rebuild(&mut ir, tmp.path(), tools) {
        Ok(m) => m,
        Err((stage, why)) => return fail(stage, why),
    };
    let mut diffs = diff(&original, &Metrics::of(&back));
    diffs.extend(looks(&shipped, &draw(&back)).err());
    let stage = if diffs.is_empty() { "pass" } else { "compare" };
    ended(stage, diffs)
}

type Drawn = Result<Vec<u8>, String>;

/// Drawn without textures: the rebuild has none of its own, and the
/// checker shows a wrong UV as well as any texture.
fn draw(ir: &ModelIr) -> Drawn {
    let opts = Options {
        size: 256,
        ..Options::default()
    };
    let drawn = prybar_render::render(ir, &opts, &mut NoTextures);
    let png = drawn.and_then(|r| r.image.png());
    png.map_err(|e| format!("render: {e}"))
}

/// What is wrong when the two pictures differ too much. A model with
/// nothing to draw (a blank first choice) must still have nothing.
fn looks(shipped: &Drawn, rebuilt: &Drawn) -> Result<(), String> {
    let (shipped, rebuilt) = match (shipped, rebuilt) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(a), Err(b)) if a == b => return Ok(()),
        (Err(e), _) | (_, Err(e)) => return Err(e.clone()),
    };
    let changed = picture::diff(shipped, rebuilt, false)?;
    if changed <= picture::LIMIT {
        return Ok(());
    }
    Err(format!("render: {:.1}% of pixels changed", changed * 100.0))
}

type StageErr = (&'static str, String);

fn rebuild(ir: &mut ModelIr, tmp: &Path, tools: &Tools) -> Result<ModelIr, StageErr> {
    let (dec, game) = (tmp.join("dec"), tmp.join("game"));
    write_model(ir, &dec, false).map_err(|e| ("decompile", e.to_string()))?;
    std::fs::create_dir_all(&game).map_err(|e| ("io", e.to_string()))?;
    std::fs::copy(tools.gameinfo, game.join("gameinfo.txt")).map_err(|e| ("io", e.to_string()))?;
    let qc = batch::qc_in(&dec).ok_or(("decompile", "no .qc written".to_owned()))?;
    crate::process::compile(tools.studiomdl, &game, &qc).map_err(|e| ("compile", e))?;
    let name = ir.name.replace('\\', "/");
    let stem = game.join("models").join(name.trim_end_matches(".mdl"));
    let stem = stem.to_string_lossy().into_owned();
    load(Origin::Disk, &stem).map_err(|e| ("reparse", e.to_string()))
}
