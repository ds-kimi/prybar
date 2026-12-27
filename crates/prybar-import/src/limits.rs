use crate::report::{ImportReport, Usage};
use crate::Error;

// studiomdl's own limits (`MAXSTUDIO*` in the Source SDK).
pub const MAX_BONES: usize = 128;
pub const MAX_MATERIALS: usize = 32;
/// Per body group choice, every LOD together.
pub const MAX_VERTICES: usize = 65535;
pub const MAX_BODY_PARTS: usize = 32;
pub const MAX_LODS: usize = 8;
// `MAXSTUDIOSEQUENCES`, `MAXSTUDIOFLEXDESC` and `MAXSTUDIOFLEXCTRL`.
pub const MAX_SEQUENCES: usize = 1524;
pub const MAX_FLEXES: usize = 1024;
/// Shapes studiomdl reads for one model (`MAXSTUDIOFLEXKEYS`), counted by
/// [`crate::flex::frames`]; it stops with "Too many flexes, max 512".
pub(crate) const MAX_FLEX_FRAMES: usize = 512;
pub const MAX_CONTROLLERS: usize = 96;
/// Node poses sampled from one file: frames times nodes. A few bytes of a
/// hostile file can ask for hours; the largest player models with every
/// shared animation stay under a quarter of it.
pub(crate) const MAX_POSES: usize = 8 << 20;
/// Shape key values read from one file: vertices times keys. A face with
/// every LOD takes about a tenth.
pub(crate) const MAX_MOVES: usize = 1 << 26;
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
