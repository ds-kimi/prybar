use crate::cli::{BundleArgs, DepsArgs};
use crate::output::Output;
use prybar_service::deps::{self, BundleRequest, DepsOptions};
use prybar_service::{ExitCode, Result};
use std::path::PathBuf;
mod text;

fn options(game: &Option<String>, recursive: bool, with: &Option<PathBuf>) -> Result<DepsOptions> {
    let mut o = match game {
        Some(g) => deps::options_for_game(g, recursive)?,
        None => DepsOptions {
            with: None,
            recursive,
            game_dirs: None,
        },
    };
    o.with.clone_from(with);
    Ok(o)
}

pub fn deps(a: &DepsArgs, out: &Output) -> Result<u8> {
    let opts = options(&a.game, a.recursive, &a.with)?;
    out.progress("resolving dependencies");
    let report = deps::deps(&a.inputs, &opts)?;
    out.emit(&report, text::deps);
    Ok(code(report.failures.is_empty()))
}

pub fn bundle(a: &BundleArgs, out: &Output) -> Result<u8> {
    let req = BundleRequest {
        models: a.inputs.clone(),
        out: a.out.clone(),
        deps: options(&a.game, a.recursive, &a.with)?,
        skip_game: a.skip_game,
        overwrite: a.overwrite,
    };
    out.progress(&format!("bundling into {}", a.out.display()));
    let report = deps::bundle(&req)?;
    out.emit(&report, text::bundle);
    let clean = report.failures.is_empty() && (a.allow_missing || report.missing.is_empty());
    Ok(code(clean))
}

/// Missing files or unreadable models mean the output is usable but
/// incomplete: exit 7, like a partly failed batch.
fn code(clean: bool) -> u8 {
    match clean {
        true => ExitCode::Ok as u8,
        false => ExitCode::Partial as u8,
    }
}
