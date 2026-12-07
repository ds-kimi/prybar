use super::super::pretty;
use crate::cli::{ModeArg, SkinArgs, SkinCommand};
use crate::output::Output;
use prybar_service::skin::{self, ApplyMode, ApplyOptions, ExtractOptions, SkinOptions};
use prybar_service::{ExitCode, Result};

pub fn skin(a: &SkinArgs, out: &Output) -> Result<u8> {
    match &a.command {
        SkinCommand::List(l) => {
            out.emit(&skin::report(&l.model, &SkinOptions::default())?, pretty);
            Ok(0)
        }
        SkinCommand::Extract(e) => {
            let o = ExtractOptions {
                all_maps: e.all_maps,
                overwrite: e.overwrite,
                source: SkinOptions::default(),
            };
            out.emit(&skin::extract(&e.model, &e.out, &o)?, pretty);
            Ok(0)
        }
        SkinCommand::Status(s) => status(&s.dir, out),
        SkinCommand::Apply(p) => apply(p, out),
        SkinCommand::Replace(r) => {
            out.emit(&skin::replace(&r.dir, &r.file, &r.image)?, pretty);
            Ok(0)
        }
        SkinCommand::Revert(r) => {
            out.emit(
                &skin::revert(&r.dir, &r.file, &SkinOptions::default())?,
                pretty,
            );
            Ok(0)
        }
    }
}

/// Exit 4 when a changed file has an error, so a script can gate on it
/// before building.
fn status(dir: &std::path::Path, out: &Output) -> Result<u8> {
    let r = skin::status(dir)?;
    out.emit(&r, pretty);
    Ok(match r.ok {
        true => ExitCode::Ok as u8,
        false => ExitCode::InvalidInput as u8,
    })
}

/// Files left out (bad size, unreadable) are exit 7 when others were
/// built and 4 when nothing was.
fn apply(a: &crate::cli::SkinApplyArgs, out: &Output) -> Result<u8> {
    let o = ApplyOptions {
        mode: match a.mode {
            ModeArg::Replace => ApplyMode::Replace,
            ModeArg::Variant => ApplyMode::Variant,
        },
        suffix: a.suffix.clone(),
        force: a.force,
    };
    let r = skin::apply(&a.dir, &a.out, &o)?;
    out.emit(&r, pretty);
    Ok(match (r.skipped.is_empty(), r.built.is_empty()) {
        (true, _) => ExitCode::Ok as u8,
        (false, false) => ExitCode::Partial as u8,
        (false, true) => ExitCode::InvalidInput as u8,
    })
}
