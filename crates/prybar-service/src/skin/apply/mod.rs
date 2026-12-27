//! Edited PNGs back to VTF (and VMT for variants) in an addon-layout
//! folder, encoded like the textures they replace.

mod guard;
mod plain;
mod usage;
mod variant;

use super::status::{check, Level, State};
use super::work::manifest::{self, header_bytes, Manifest, WorkTexture};
use crate::texture::{encode_image, EncodeSettings};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ApplyMode {
    /// Original paths: the folder overrides the stock files when mounted
    /// as an addon, with no recompile.
    #[default]
    Replace,
    /// New `<name>_<suffix>` VMT and VTF beside the originals, which are
    /// left alone; used through sub-materials or `$texturegroup`.
    Variant,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApplyOptions {
    pub mode: ApplyMode,
    /// Variant name suffix (`a-z`, `0-9`, `_`); `custom` when `None`.
    pub suffix: Option<String>,
    /// Replace files in `out` that apply did not write.
    pub force: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApplyReport {
    pub dir: PathBuf,
    pub out: PathBuf,
    pub mode: ApplyMode,
    pub built: Vec<Built>,
    pub unchanged: usize,
    pub skipped: Vec<Skip>,
    /// How to see or ship the result.
    pub how_to_use: Vec<String>,
    /// Variant mode: QC lines adding a skin family with the variants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qc: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Built {
    pub file: PathBuf,
    /// Game path (`materials/...`).
    pub path: String,
    /// The work PNG it was made from; `None` for a VMT.
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Skip {
    pub file: String,
    pub reason: String,
}

/// One file to write: game path, bytes, and its report line.
#[derive(Clone)]
pub(crate) struct Output {
    path: String,
    bytes: Vec<u8>,
    from: Option<String>,
    notes: Vec<String>,
}

/// Builds every changed PNG of the work folder `dir` into `out`.
/// Everything is encoded before anything is written, and nothing is
/// written when a target exists that apply did not make (unless
/// `force`), so a refused run leaves `out` as it was.
pub fn apply(dir: &Path, out: &Path, o: &ApplyOptions) -> Result<ApplyReport> {
    let out = &guard::out_folder(out)?;
    let mut man = manifest::read(dir)?;
    let suffix = variant::suffix(o)?;
    let (done, skipped, unchanged) = encode_all(dir, &man);
    let mut outputs: Vec<Output> = Vec::new();
    for (t, o) in &done {
        let path = suffix
            .as_deref()
            .map_or(t.vtf.clone(), |s| variant::renamed(&t.vtf, s));
        outputs.push(Output { path, ..o.clone() });
    }
    if let Some(s) = suffix.as_deref() {
        outputs.extend(variant::vmts(&man, &done, s)?);
    }
    guard::check(out, &man, &outputs, o.force)?;
    // Recorded even when a write fails midway, so a retry still knows
    // the files already written are its own.
    // The first failure is the one reported: a full disk fails both.
    let written = guard::write(out, &mut man, outputs);
    let saved = manifest::write(dir, &man);
    let built = written?;
    saved?;
    let (how_to_use, qc) = usage::usage(&man, &done, out, suffix.as_deref());
    #[rustfmt::skip]
    return Ok(ApplyReport { dir: dir.to_owned(), out: out.to_owned(), mode: o.mode, built, unchanged, skipped, how_to_use, qc });
}

/// Encodes each changed PNG like its original; files with an error, or
/// that the encoder refuses, are skipped with the reason.
fn encode_all(dir: &Path, man: &Manifest) -> (Vec<(WorkTexture, Output)>, Vec<Skip>, usize) {
    let (mut done, mut skipped, mut same) = (Vec::new(), Vec::new(), 0);
    for t in &man.textures {
        match one(dir, t) {
            Ok(Some(o)) => done.push((t.clone(), o)),
            Ok(None) => same += 1,
            Err(reason) => skipped.push(Skip {
                file: t.file.clone(),
                reason,
            }),
        }
    }
    (done, skipped, same)
}

/// The encoded file for `t`; `None` when unchanged, the reason when it
/// cannot be built. Warnings ride along as notes.
fn one(dir: &Path, t: &WorkTexture) -> std::result::Result<Option<Output>, String> {
    let (f, img) = match check(dir, t) {
        State::Same => return Ok(None),
        State::Missing => return Err("the work file is missing".into()),
        State::Changed(f, img) => (f, img),
    };
    let (errors, warnings): (Vec<_>, Vec<_>) = f
        .problems
        .into_iter()
        .partition(|p| p.level == Level::Error);
    let (Some(img), true) = (img, errors.is_empty()) else {
        let why: Vec<String> = errors.into_iter().map(|p| p.message).collect();
        return Err(why.join("; "));
    };
    let header = header_of(t).ok_or("skin.json holds no readable VTF header")?;
    let e =
        encode_image(img, Some(&header), &EncodeSettings::default()).map_err(|e| e.to_string())?;
    let mut notes = e.notes;
    notes.extend(warnings.into_iter().map(|p| p.message));
    #[rustfmt::skip]
    return Ok(Some(Output { path: t.vtf.clone(), bytes: e.bytes, from: Some(t.file.clone()), notes }));
}

/// The original VTF header `t` was extracted from: the "like" template
/// its PNG is encoded with. `None` when `skin.json` holds no readable one.
pub fn header_of(t: &WorkTexture) -> Option<prybar_vtf::Header> {
    header_bytes(&t.header).and_then(|b| prybar_vtf::Header::parse(&b).ok())
}
