use super::{stage, stock, Dep, DepFailure, DepOrigin, DepsOptions};
use crate::package::Format;
use crate::{Result, ServiceError};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BundleFormat {
    /// A game-layout folder (`models/`, `materials/`, `sound/`).
    Folder,
    Gma,
    Vpk,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleRequest {
    /// Model inputs, as for `deps`.
    pub models: Vec<String>,
    /// A folder, or a `.gma` / `.vpk` file: the extension decides.
    pub out: PathBuf,
    pub deps: DepsOptions,
    /// Leave out files found in a game folder or its VPKs: players
    /// already have them, and stock content is not the modder's to ship.
    pub skip_game: bool,
    /// Write over an existing file, or into a folder that is not empty.
    /// A folder is merged into, not cleared: files already there stay.
    pub overwrite: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skipped {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BundleReport {
    pub out: PathBuf,
    pub format: BundleFormat,
    /// Game paths written, in dependency order.
    pub files: Vec<String>,
    pub skipped: Vec<Skipped>,
    /// Files the models need that no root holds: the bundle lacks them.
    pub missing: Vec<String>,
    pub failures: Vec<DepFailure>,
}

/// Copies exactly the files `deps` finds into a folder, or packs them
/// into a `.gma` (with a generated `addon.json`) or a `.vpk`.
pub fn bundle(req: &BundleRequest) -> Result<BundleReport> {
    let format = format_of(&req.out)?;
    let occupied =
        req.out.is_file() || std::fs::read_dir(&req.out).is_ok_and(|mut d| d.next().is_some());
    if occupied && !req.overwrite {
        let out = req.out.display();
        return Err(ServiceError::Usage(format!(
            "{out} already exists; allow overwrite to replace it"
        )));
    }
    let report = super::deps(&req.models, &req.deps)?;
    let games = req.skip_game.then(|| stock::folders(&req.deps));
    let (keep, skipped) = select(&report.files, format, games.as_deref());
    // The first model's name titles a GMA, as a modder would name it.
    let title = report.models.first().and_then(|m| Path::new(m).file_stem());
    let title = title.map_or("bundle".into(), |t| t.to_string_lossy());
    let files = match format {
        BundleFormat::Folder => stage::copy(&keep, &req.out)?,
        BundleFormat::Gma => stage::packed(&keep, &req.out, Some(&title))?,
        BundleFormat::Vpk => stage::packed(&keep, &req.out, None)?,
    };
    Ok(BundleReport {
        out: req.out.clone(),
        format,
        files,
        skipped,
        missing: report.missing,
        failures: report.failures,
    })
}

fn format_of(out: &Path) -> Result<BundleFormat> {
    match Format::from_path(out) {
        None => Ok(BundleFormat::Folder),
        Some(Format::Gma) => Ok(BundleFormat::Gma),
        Some(Format::Vpk) => Ok(BundleFormat::Vpk),
        Some(_) => Err(ServiceError::Usage(format!(
            "{}: can bundle into a folder, a .gma or a .vpk",
            out.display()
        ))),
    }
}

/// The files that go in, and why the others found do not. Missing files
/// and sound script names have nothing to copy.
///
/// `games` are the folders whose content stays out, if it is to.
fn select<'a>(
    files: &'a [Dep],
    format: BundleFormat,
    games: Option<&[PathBuf]>,
) -> (Vec<&'a Dep>, Vec<Skipped>) {
    let (mut keep, mut skipped) = (Vec::new(), Vec::new());
    for d in files {
        let reason = match d.origin {
            DepOrigin::Missing | DepOrigin::NotAFile => continue,
            _ if games.is_some_and(|g| stock::is_stock(d, g)) => Some("stock game content"),
            _ if format == BundleFormat::Gma => prybar_gma::rejection(&d.path),
            _ => None,
        };
        match reason {
            Some(r) => skipped.push(Skipped {
                path: d.path.clone(),
                reason: r.to_owned(),
            }),
            None => keep.push(d),
        }
    }
    (keep, skipped)
}
