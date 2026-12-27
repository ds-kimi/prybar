//! Round-trip harness over real game models, in two modes.
//!
//! `prybar-roundtrip [count per package] [report dir]` decompiles models,
//! rebuilds them with the game's own studiomdl and checks the rebuild
//! matches the original.
//!
//! `--mode gltf [--model REF]...` exports models to glTF, sends them
//! through Blender and back as a user would, and checks what returns.
//!
//! Needs a local Garry's Mod install (`PRYBAR_GMOD_DIR` or Steam
//! detection); exits 0 with a skip message when there is none, since
//! assets are never committed.

mod args;
mod compare;
#[cfg(test)]
mod compare_tests;
mod gltf;
mod metrics;
mod picture;
mod placed;
mod process;
mod qc;
mod report;
mod sample;

use args::{Args, Mode};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = match args::parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    // Models named on the command line need no game.
    if args.mode == Mode::Gltf && !args.models.is_empty() {
        return finish(&args, &gltf::run_all(&args.models, &args));
    }
    let Some(root) = prybar_tools::paths::gmod_dir() else {
        eprintln!("skip: no Garry's Mod install (set PRYBAR_GMOD_DIR)");
        return ExitCode::SUCCESS;
    };
    let results = match args.mode {
        Mode::Qc => qc::run_all(&root, args.count),
        Mode::Gltf => gltf::run_all(&gltf::default_models(&root), &args),
    };
    finish(&args, &results)
}

fn finish(args: &Args, results: &[report::CaseResult]) -> ExitCode {
    if let Err(e) = report::write(&args.out, results) {
        eprintln!("cannot write report: {e}");
        return ExitCode::FAILURE;
    }
    let pass = report::pass_count(results);
    println!(
        "{pass} / {} pass, report in {}",
        results.len(),
        args.out.display()
    );
    let ok = good_enough(args.mode, pass, results.len());
    ExitCode::from(if ok { 0 } else { 1 })
}

/// A run that found no model checked nothing, so it is no pass.
fn good_enough(mode: Mode, pass: usize, all: usize) -> bool {
    all > 0
        && match mode {
            // The plan's bar: 90% of the sample must survive the rebuild.
            Mode::Qc => pass * 10 >= all * 9,
            // A handful of picked models: each one counts.
            Mode::Gltf => pass == all,
        }
}
