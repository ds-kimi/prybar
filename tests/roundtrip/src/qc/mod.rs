mod batch;

pub use batch::run_all;

use crate::compare::diff;
use crate::metrics::Metrics;
use crate::picture;
use crate::report::CaseResult;
use prybar_service::model::{load, render, write_model, RenderOptions};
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
    let original = Metrics::of(&ir);
    let tmp = match tempfile::tempdir() {
        Ok(t) => t,
        Err(e) => return fail("io", e.to_string()),
    };
    let (rebuilt, file) = match rebuild(&mut ir, tmp.path(), tools) {
        Ok(m) => m,
        Err((stage, why)) => return fail(stage, why),
    };
    let mut diffs = diff(&original, &rebuilt);
    let shipped = format!("{}:{stem}.mdl", pkg.path().display());
    diffs.extend(looks(&shipped, &file).err());
    let stage = if diffs.is_empty() { "pass" } else { "compare" };
    ended(stage, diffs)
}

/// Both models through prybar's own renderer; textures come from the
/// configured games either way.
fn looks(shipped: &str, rebuilt: &str) -> Result<(), String> {
    let opts = RenderOptions {
        size: 256,
        ..RenderOptions::default()
    };
    let png = |arg: &str| render(arg, &opts).map(|r| r.png);
    let png = |arg: &str| png(arg).map_err(|e| format!("render: {e}"));
    let changed = picture::diff(&png(shipped)?, &png(rebuilt)?)?;
    if changed <= picture::LIMIT {
        return Ok(());
    }
    Err(format!("render: {:.1}% of pixels changed", changed * 100.0))
}

type StageErr = (&'static str, String);

fn rebuild(
    ir: &mut prybar_mdl::ModelIr,
    tmp: &Path,
    tools: &Tools,
) -> Result<(Metrics, String), StageErr> {
    let (dec, game) = (tmp.join("dec"), tmp.join("game"));
    write_model(ir, &dec, false).map_err(|e| ("decompile", e.to_string()))?;
    std::fs::create_dir_all(&game).map_err(|e| ("io", e.to_string()))?;
    std::fs::copy(tools.gameinfo, game.join("gameinfo.txt")).map_err(|e| ("io", e.to_string()))?;
    let qc = batch::qc_in(&dec).ok_or(("decompile", "no .qc written".to_owned()))?;
    crate::process::compile(tools.studiomdl, &game, &qc).map_err(|e| ("compile", e))?;
    let name = ir.name.replace('\\', "/");
    let stem = game.join("models").join(name.trim_end_matches(".mdl"));
    let stem = stem.to_string_lossy().into_owned();
    let back = load(Origin::Disk, &stem).map_err(|e| ("reparse", e.to_string()))?;
    Ok((Metrics::of(&back), format!("{stem}.mdl")))
}
