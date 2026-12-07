//! Which work PNGs changed since extract, and what is wrong with them.

use super::work::manifest::{self, WorkTexture};
use super::work::png;
use super::AlphaRole;
use crate::texture::{load_image, nearest_pot};
use crate::Result;
use prybar_vtf::Image;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct SkinStatus {
    pub dir: PathBuf,
    pub model: String,
    pub changed: Vec<FileStatus>,
    pub unchanged: usize,
    /// Work files that were deleted or renamed: apply leaves them out.
    pub missing: Vec<String>,
    /// No changed file has an error: `apply` would build every one.
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileStatus {
    pub file: String,
    pub vtf: String,
    pub width: u32,
    pub height: u32,
    pub problems: Vec<Problem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Apply skips the file.
    Error,
    /// Apply builds it, but the result may not look as meant.
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub level: Level,
    pub message: String,
}

/// The state of every PNG listed in `dir/skin.json`.
pub fn status(dir: &Path) -> Result<SkinStatus> {
    let man = manifest::read(dir)?;
    let mut s = SkinStatus {
        dir: dir.to_owned(),
        model: man.model.clone(),
        changed: Vec::new(),
        unchanged: 0,
        missing: Vec::new(),
        ok: true,
    };
    for t in &man.textures {
        match check(dir, t) {
            State::Missing => s.missing.push(t.file.clone()),
            State::Same => s.unchanged += 1,
            State::Changed(f, _) => s.changed.push(f),
        }
    }
    let error = |p: &Problem| p.level == Level::Error;
    s.ok = !s.changed.iter().any(|f| f.problems.iter().any(error));
    Ok(s)
}

pub(crate) enum State {
    Missing,
    Same,
    /// With the decoded pixels unless the file could not be read.
    Changed(FileStatus, Option<Image>),
}

/// Compares the work file of `t` with what extract wrote.
pub(crate) fn check(dir: &Path, t: &WorkTexture) -> State {
    let path = dir.join(&t.file);
    let Ok(bytes) = std::fs::read(&path) else {
        return State::Missing;
    };
    if png::hash(&bytes) == t.hash {
        return State::Same;
    }
    #[rustfmt::skip]
    let mut f = FileStatus { file: t.file.clone(), vtf: t.vtf.clone(), width: 0, height: 0, problems: Vec::new() };
    match load_image(&path) {
        Ok(img) => {
            (f.width, f.height) = (img.width, img.height);
            f.problems = problems(t, &img);
            State::Changed(f, Some(img))
        }
        Err(e) => {
            let message = format!("cannot be read: {e}");
            f.problems.push(Problem {
                level: Level::Error,
                message,
            });
            State::Changed(f, None)
        }
    }
}

/// A size the engine cannot load is an error; an aspect ratio that
/// stretches the UVs, or a touched alpha the material uses, a warning.
fn problems(t: &WorkTexture, img: &Image) -> Vec<Problem> {
    let (w, h, o) = (img.width, img.height, &t.original);
    let mut out = Vec::new();
    let mut add = |level, message| out.push(Problem { level, message });
    if !w.is_power_of_two() || !h.is_power_of_two() {
        let near = format!("{}x{}", nearest_pot(w), nearest_pot(h));
        add(
            Level::Error,
            format!("{w}x{h} is not a power of two (nearest {near})"),
        );
    }
    if u64::from(w) * u64::from(o.height) != u64::from(h) * u64::from(o.width) {
        let was = format!("{}x{}", o.width, o.height);
        let why = format!("aspect ratio changed from {was} to {w}x{h}: it stretches on the model");
        add(Level::Warning, why);
    }
    let same_size = (w, h) == (o.width, o.height);
    if same_size && t.alpha_role != AlphaRole::None && png::alpha_hash(img) != t.alpha_hash {
        let role = serde_json::to_value(t.alpha_role).ok();
        let role = role.as_ref().and_then(|v| v.as_str()).unwrap_or("unknown");
        add(
            Level::Warning,
            format!("alpha changed, but the material uses it ({role})"),
        );
    }
    out
}

/// `dir/skin.json` as extract wrote it, for a viewer that maps work
/// files back to materials.
pub fn work_manifest(dir: &Path) -> Result<manifest::Manifest> {
    manifest::read(dir)
}
