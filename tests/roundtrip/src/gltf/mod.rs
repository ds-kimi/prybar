//! MDL -> glTF -> Blender -> glTF, compared piece by piece.

mod blender;
mod compare;
mod facts;
mod read;
#[cfg(test)]
mod tests;
mod trip;

use crate::args::Args;
use crate::report::CaseResult;
use rayon::prelude::*;
use std::path::Path;

/// A prop with skins, a rigged NPC with LODs, a face with flexes.
const MODELS: [&str; 3] = [
    "models/props_c17/oildrum001.mdl",
    "models/headcrabclassic.mdl",
    "models/kleiner.mdl",
];

/// Every model in parallel, and each model's Blender runs too: rayon
/// caps the total at one Blender per core.
pub fn run_all(root: &Path, args: &Args) -> Vec<CaseResult> {
    let pkg = root.join("sourceengine/hl2_misc_dir.vpk");
    let default = MODELS.map(|m| format!("{}:{m}", pkg.display()));
    let models = if args.models.is_empty() {
        default.to_vec()
    } else {
        args.models.clone()
    };
    models.par_iter().map(|m| case(m, args)).collect()
}

fn case(model: &str, args: &Args) -> CaseResult {
    let inner = model.rsplit(':').next().unwrap_or(model);
    let (stage, diffs, facts) = match trip::run(model, &args.out.join("gltf"), args.includes) {
        Ok((diffs, facts)) if diffs.is_empty() => ("pass", diffs, facts),
        Ok((diffs, facts)) => ("compare", diffs, facts),
        Err(why) => ("blender", vec![why], Vec::new()),
    };
    CaseResult {
        model: inner.trim_end_matches(".mdl").to_owned(),
        stage,
        diffs,
        facts,
    }
}
