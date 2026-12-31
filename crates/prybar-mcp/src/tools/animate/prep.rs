use super::given::{bones, other};
use crate::guard;
use crate::params::{AnimateArgs, AnimatePreviewArgs};
use crate::tools::scene::{fits, motion, options};
use prybar_service::model::{AnimateOptions, Beside, RenderOptions, SpecInput, PREVIEW_CELLS};
use prybar_service::{Result, ServiceError};
use std::path::PathBuf;

const MAX_SPECS: usize = 16;

/// A call whose arguments are fine.
pub struct Work {
    pub specs: Vec<SpecInput>,
    pub opts: AnimateOptions,
    /// How to draw it, and where to write that besides sending it.
    pub picture: Option<(RenderOptions, Option<PathBuf>)>,
    pub beats: bool,
    /// A second model in the picture.
    pub other: Option<Beside>,
}

pub fn prepared(a: &AnimateArgs) -> Result<Work> {
    check(a)?;
    let preview = match &a.preview {
        // An empty one, through serde so that its defaults are the same.
        None if a.out.is_none() => serde_json::from_str("{}").ok(),
        _ => None,
    };
    let preview = a.preview.as_ref().or(preview.as_ref());
    Ok(Work {
        specs: specs(a)?,
        opts: AnimateOptions {
            like: guard::model_arg("model", &a.model)?,
            out: guard::optional_absolute("out", a.out.as_deref())?,
            game: a.game.clone().filter(|_| a.compile),
            bones: bones(a.bones.as_ref())?,
            check: false,
            glb: a.glb,
            overwrite: a.overwrite,
            lua: a.lua,
        },
        picture: preview.map(picture).transpose()?,
        beats: a.beats,
        other: a.other.as_ref().map(other).transpose()?,
    })
}

/// Arguments that need each other, or exclude each other.
fn check(a: &AnimateArgs) -> Result<()> {
    let usage = |why: &str| Err(ServiceError::Usage(why.into()));
    guard::confirmed("overwrite", a.overwrite, a.confirm)?;
    if a.out.is_none() && (a.compile || a.glb || a.lua) {
        return usage("out: needed for compile, glb and lua");
    }
    if a.compile && a.game.is_none() {
        return usage("game: needed for compile, see games_list");
    }
    if a.other.is_some() && a.out.is_some() && a.preview.is_none() {
        return usage("other: is only for the picture, so give preview too");
    }
    let still = a.bones.is_some() && a.specs.is_empty() && a.spec_files.is_empty();
    let moves = a.preview.as_ref().map(|p| motion(&p.motion)).transpose()?;
    if still && (a.beats || a.other.is_some() || moves.is_some_and(|m| m.any())) {
        return usage(
            "specs: bones alone do not move, so there is no strip, trail, gif, beats or other",
        );
    }
    Ok(())
}

fn specs(a: &AnimateArgs) -> Result<Vec<SpecInput>> {
    let count = a.spec_files.len() + a.specs.len();
    let least = usize::from(a.bones.is_none());
    if !(least..=MAX_SPECS).contains(&count) {
        let why = format!("specs: expected 1 to {MAX_SPECS} specs, with spec_files");
        return Err(ServiceError::Usage(why));
    }
    let file = |(i, f): (usize, &String)| {
        let path = guard::absolute(&format!("spec_files[{i}]"), f)?;
        Ok(SpecInput::File(path))
    };
    let files = a.spec_files.iter().enumerate().map(file);
    let text = |(i, s): (usize, &serde_json::Map<_, _>)| {
        let json = serde_json::to_vec(s).map_err(|e| ServiceError::Tool(e.to_string()))?;
        Ok(SpecInput::Text(format!("specs[{i}]"), json))
    };
    files.chain(a.specs.iter().enumerate().map(text)).collect()
}

fn picture(p: &AnimatePreviewArgs) -> Result<(RenderOptions, Option<PathBuf>)> {
    let mut m = motion(&p.motion)?;
    if m.strip.is_none() && m.trails.is_empty() {
        m.strip = Some(PREVIEW_CELLS);
    }
    let file = p.file.as_deref().map(|f| guard::png("preview.file", f));
    let opts = options(&p.look, m)?;
    fits(&opts)?;
    Ok((opts, file.transpose()?))
}
