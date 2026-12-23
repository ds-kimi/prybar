//! Which imported models there is something of to show in 3D.

use std::path::PathBuf;

use prybar_service::import::{ImportReport, ImportedModel, Status, WrittenMaterial};

/// The compiled model in the game, when there is one.
pub fn compiled(m: &ImportedModel) -> Option<&PathBuf> {
    m.compile.as_ref()?.mdl.as_ref()
}

/// What model `ix` can show in 3D. Of several with one name, the game
/// holds only the last one compiled.
pub fn showable(report: &ImportReport, ix: usize) -> Option<&PathBuf> {
    let mdl = compiled(report.models.get(ix)?)?;
    let later = &report.models[ix + 1..];
    let lost = later.iter().any(|m| compiled(m) == Some(mdl));
    (!lost).then_some(mdl)
}

/// The project folder, when materials are there that the game lacks. If
/// it has them all, copies of an older import must not hide them.
pub fn project(m: &ImportedModel) -> Option<PathBuf> {
    let dir = m.out_dir.display().to_string();
    let mut all = m.materials.iter();
    let here =
        |k: &WrittenMaterial| k.status == Status::Written || k.location.as_ref() == Some(&dir);
    all.any(here).then(|| m.out_dir.clone())
}
