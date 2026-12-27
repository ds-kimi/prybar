//! The import, written under the names a QC uses.

mod body;
mod find;
mod folder;
mod left;
mod made;
mod motion;
mod scaled;
mod shapes;
mod summed;

pub use folder::Folder;
use scaled::scale;

use prybar_export::smd::physics_smd;

use super::refs::{Ref, What};
use crate::read::Files;
use crate::report::some;
use crate::Import;

const KEPT: &str = "files the QC names are not in the import and were copied as they are";

const JOINTS: &str = "a ragdoll's collision stays as it is, one collision mesh cannot replace it";

/// What became of a reference.
pub enum Put {
    /// Written from the import.
    Text(String),
    /// The import has this, but the file next to the QC is better.
    Spare(String),
    /// The import has nothing for it: the file next to the QC is kept.
    Keep,
}

/// Writes a file for each of `refs`, and says what the QC leaves out.
pub fn all(
    import: &mut Import,
    refs: &[Ref],
    (out, files): (&mut Folder, &mut dyn Files),
    warnings: &mut Vec<String>,
) {
    summed::adopt(import, refs);
    let mut used = left::Used::default();
    let (mut kept, mut made) = (Vec::new(), Vec::new());
    let mut size = 1.0;
    for one in refs {
        // The file must be as small as `$scale` makes it large.
        scale(&mut import.ir, size / one.scale);
        size = one.scale;
        match put(import, (one, refs), &mut used, warnings) {
            Put::Text(text) => out.write(one, text, warnings),
            Put::Spare(text) => made::keep((one, text), (out, files), &mut made, warnings),
            Put::Keep => kept.extend(out.keep(one, files, warnings)),
        }
    }
    scale(&mut import.ir, size);
    made::tell(&made, warnings);
    if !kept.is_empty() {
        let note = format!("{} {KEPT} ({})", kept.len(), some(&kept));
        import.report.notes.push(note);
    }
    left::tell(import, &used, warnings);
}

fn put(
    import: &Import,
    (one, refs): (&Ref, &[Ref]),
    used: &mut left::Used,
    warnings: &mut Vec<String>,
) -> Put {
    let ir = &import.ir;
    match &one.what {
        What::Body { .. } | What::Lod { .. } => body::put(ir, (one, refs), used),
        What::Shapes { .. } => shapes::put(ir, (one, refs), used, warnings),
        What::Motion { .. } => motion::put(import, one, used, warnings),
        What::Collision(hulls) => {
            let text = physics_smd(ir);
            used.physics |= text.is_some();
            let lacks = hulls.lacks(ir);
            warnings.extend(lacks.map(|w| format!("{}: {w}", one.at)));
            text.map_or(Put::Keep, Put::Text)
        }
        What::Joints => {
            if ir.physics.is_some() {
                used.physics = true;
                warnings.push(format!("{}: {JOINTS}", one.at));
            }
            Put::Keep
        }
        What::Other => Put::Keep,
    }
}
