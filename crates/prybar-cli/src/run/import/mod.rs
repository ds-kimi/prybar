mod text;

pub use text::compiled;

use super::batch_code;
use crate::cli::{ImportArgs, UnitsArg, UpArg};
use crate::output::Output;
use prybar_service::import::{self, ImportOptions, ImportReport, ImportedModel, Up};
use prybar_service::model::{Failure, GltfUnits};
use prybar_service::Result;

pub fn import(a: &ImportArgs, out: &Output) -> Result<u8> {
    // The same callback hears of each input, then of each QC compiling.
    let progress = |m: &str| {
        let verb = match m.ends_with(".qc") {
            true => "compiling",
            false => "importing",
        };
        out.progress(&format!("{verb} {m}"));
    };
    let report = import::import(&a.inputs, &options(a), &progress)?;
    out.emit(&report, text::text);
    Ok(code(&report))
}

fn options(a: &ImportArgs) -> ImportOptions {
    ImportOptions {
        out: a.out.clone(),
        recursive: a.recursive,
        flat: a.flat,
        game: a.game.clone(),
        compile: a.compile,
        like: a.like.clone(),
        name: a.name.clone(),
        units: a.units.map(|u| match u {
            UnitsArg::Meters => GltfUnits::Meters,
            UnitsArg::Source => GltfUnits::Source,
        }),
        up: match a.up {
            UpArg::Y => Up::Y,
            UpArg::Z => Up::Z,
        },
        scale: a.scale,
        fps: a.fps,
        overwrite: a.overwrite,
        no_materials: a.no_materials,
        cancel: None,
    }
}

/// A project that failed to compile counts as a failed model, so the
/// exit code is 6 when none compiled and 7 when some did.
fn code(r: &ImportReport) -> u8 {
    let compiled = |m: &ImportedModel| m.compile.as_ref().map_or(0, |c| c.item.code);
    let uncompiled = r.models.iter().filter(|m| compiled(m) != 0);
    let uncompiled = uncompiled.map(|m| Failure {
        input: m.input.clone(),
        error: String::new(),
        code: compiled(m),
    });
    let bad: Vec<Failure> = r.failures.iter().cloned().chain(uncompiled).collect();
    batch_code(r.models.iter().filter(|m| compiled(m) == 0).count(), &bad)
}
