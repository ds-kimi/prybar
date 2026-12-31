mod bones;
mod generate;
mod look;
mod preview;
mod text;

use crate::cli::{AnimateArgs, AnimateCommand, AnimateMakeArgs, AnimateRigArgs};
use crate::output::Output;
use prybar_service::model::{self, AnimateOptions, SpecInput};
use prybar_service::{Result, ServiceError};

pub fn animate(a: &AnimateArgs, out: &Output) -> Result<u8> {
    match &a.command {
        AnimateCommand::Rig(a) => rig(a, out),
        AnimateCommand::Make(a) => make(a, out),
        AnimateCommand::Preview(a) => preview::preview(a, out),
        AnimateCommand::Bones(a) => bones::bones(a, out),
        AnimateCommand::Beats(a) => look::beats(a, out),
        AnimateCommand::Check(a) => look::check(a, out),
        AnimateCommand::Generate(a) => generate::generate(a, out),
        AnimateCommand::Setup(a) => generate::setup(a, out),
        AnimateCommand::Schema => {
            let schema = serde_json::from_str::<serde_json::Value>(model::ANIMATE_SCHEMA);
            let schema = schema.map_err(|e| ServiceError::invalid("schema", e))?;
            out.emit(&schema, |_| model::ANIMATE_SCHEMA.to_owned());
            Ok(0)
        }
    }
}

fn rig(a: &AnimateRigArgs, out: &Output) -> Result<u8> {
    let stand = (a.sequence.as_deref(), a.frame);
    let bones = a.bones.clone().map(SpecInput::from);
    let like = (&*a.model, bones.as_ref());
    out.emit(&model::rig(like, stand, a.no_includes)?, crate::run::pretty);
    Ok(0)
}

/// A project that did not compile gives studiomdl's exit code.
fn make(a: &AnimateMakeArgs, out: &Output) -> Result<u8> {
    let opts = AnimateOptions {
        like: a.like.clone(),
        out: a.out.clone(),
        game: a.game.clone().filter(|_| a.compile),
        bones: a.bones.clone().map(SpecInput::from),
        check: a.check_only,
        glb: a.glb,
        overwrite: a.overwrite,
        lua: a.lua,
    };
    let progress = |m: &str| out.progress(&format!("compiling {m}"));
    let specs: Vec<_> = a.specs.iter().cloned().map(SpecInput::from).collect();
    let made = model::animate(&specs, &opts, &progress)?;
    out.emit(&made, text::text);
    let compiled = made.project.and_then(|p| p.compile);
    Ok(compiled.map_or(0, |c| c.item.code))
}
