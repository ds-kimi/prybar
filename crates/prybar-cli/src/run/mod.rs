//! One handler per command; each returns the exit code.

mod animate;
mod compile;
mod deps;
mod download;
mod export;
mod find;
mod import;
mod model;
mod package;
mod publish;
mod scene;
mod texture;
mod tools;
mod workshop;

use crate::cli::Command;
use crate::output::Output;
use prybar_service::Result;

pub fn run(cmd: Command, out: &Output) -> u8 {
    let result: Result<u8> = match cmd {
        Command::Inspect(a) => model::inspect(&a, out),
        Command::Decompile(a) => model::decompile(&a, out),
        Command::Export(a) => export::export(&a, out),
        Command::Import(a) => import::import(&a, out),
        Command::Render(a) => scene::render(&a, out),
        Command::Measure(a) => scene::measure(&a, out),
        Command::Animate(a) => animate::animate(&a, out),
        Command::Deps(a) => deps::deps(&a, out),
        Command::Bundle(a) => deps::bundle(&a, out),
        Command::Find(a) => find::find(&a, out),
        Command::List(a) => package::list(&a, out),
        Command::Unpack(a) => package::unpack(&a, out),
        Command::Pack(a) => package::pack(&a, out),
        Command::Compile(a) => compile::compile(&a, out),
        Command::View(a) => tools::view(&a, out),
        Command::Publish(a) => publish::publish(&a, out),
        Command::Workshop(a) => workshop::workshop(&a, out),
        Command::Texture(a) => texture::texture(&a, out),
        Command::Skin(a) => texture::skin(&a, out),
        Command::Privacy(a) => workshop::privacy(&a, out),
        Command::Games(a) => tools::games(&a, out),
        Command::Version(a) => crate::update::version(&a, out),
        Command::SelfUpdate => crate::update::self_update(out),
    };
    result.unwrap_or_else(|e| out.error(&e))
}

/// Human output for reports that have no dedicated layout.
fn pretty<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string_pretty(value).map_or_else(|e| format!("{e}\n"), |s| s + "\n")
}

/// PNG bytes under another extension are a broken file, and `-o` naming
/// the model or texture itself would destroy it.
fn png_out(out: &std::path::Path) -> Result<()> {
    match out.extension() {
        Some(e) if !e.eq_ignore_ascii_case("png") => Err(prybar_service::ServiceError::Usage(
            format!("--out: `{}` must end in .png", out.display()),
        )),
        _ => Ok(()),
    }
}

/// Nothing done: the failures' shared code (not found, invalid...) or 4
/// when they differ. Some done: 7, so scripts can tell "some output is
/// usable" from "none is".
fn batch_code(done: usize, failures: &[prybar_service::model::Failure]) -> u8 {
    use prybar_service::ExitCode;
    let Some(first) = failures.first() else {
        return ExitCode::Ok as u8;
    };
    if done > 0 {
        return ExitCode::Partial as u8;
    }
    match failures.iter().all(|f| f.code == first.code) {
        true => first.code,
        false => ExitCode::InvalidInput as u8,
    }
}
