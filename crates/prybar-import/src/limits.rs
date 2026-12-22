use crate::report::{ImportReport, Usage};
use crate::Error;

// studiomdl's own limits (`MAXSTUDIO*` in the Source SDK).
pub const MAX_BONES: usize = 128;
pub const MAX_MATERIALS: usize = 32;
/// Per body group choice, every LOD together.
pub const MAX_VERTICES: usize = 65535;
pub const MAX_BODY_PARTS: usize = 32;
pub const MAX_LODS: usize = 8;
/// Skins of one file. Not studiomdl's either: they merge into one
/// skeleton, and no real scene has this many.
pub(crate) const MAX_SKINS: usize = 1024;
/// Triangle corners read from one file. Not studiomdl's: a small file
/// can point many meshes at the same data, and this bounds the work and
/// the memory. Player models with every LOD stay under a tenth of it.
pub(crate) const MAX_CORNERS: usize = 6_000_000;

/// Files `used` in the report, or fails with `advice` when it is over.
pub(crate) fn check(
    report: &mut ImportReport,
    (what, used, max): (&'static str, usize, usize),
    advice: &str,
) -> Result<(), Error> {
    if used > max {
        return Err(Error::Limit(format!(
            "The model has {used} {what}, Source allows {max}. {advice}"
        )));
    }
    report.limits.push(Usage { what, used, max });
    Ok(())
}
