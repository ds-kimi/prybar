//! MDL -> glTF -> Blender -> glTF, compared piece by piece.

mod blender;
mod compare;
mod facts;
mod import;
mod like;
mod paint;
mod project;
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

pub fn default_models(root: &Path) -> Vec<String> {
    let pkg = root.join("sourceengine/hl2_misc_dir.vpk");
    MODELS.map(|m| format!("{}:{m}", pkg.display())).to_vec()
}

/// Every model in parallel, and each model's Blender runs too: rayon
/// caps the total at one Blender per core. Each has its own folder, as
/// two may share a file name.
pub fn run_all(models: &[String], args: &Args) -> Vec<CaseResult> {
    let dir = args.out.join("gltf");
    let one = |(i, m): (usize, &String)| case(m, &dir.join(i.to_string()), args.includes);
    models.par_iter().enumerate().map(one).collect()
}

fn case(model: &str, out: &Path, includes: bool) -> CaseResult {
    let inner = model.rsplit(':').next().unwrap_or(model);
    let (stage, diffs, facts) = match trip::run(model, out, includes) {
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
