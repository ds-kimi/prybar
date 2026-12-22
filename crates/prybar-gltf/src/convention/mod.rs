//! What the writer and `prybar-import` must agree on: the unit and axis
//! conversion, how body group nodes are named, and the data string that
//! carries what glTF has no place for. Kept in one place so the reader
//! can never drift from the writer.

mod name;
mod record;
mod unique;

pub use name::{choice_name, parse_choice, ChoiceName};
pub use record::{
    MaterialPaths, Record, RecordedAttachment, RecordedPart, RecordedSequence, MAX_NAME,
    RECORD_VERSION,
};
pub use unique::Names;

use crate::Units;

/// Key of the data string in a node's `extras`.
pub const EXTRAS_KEY: &str = "prybar";
/// An empty named `attachment:<name>` is a `$attachment`. It hangs from
/// the armature in model space (Blender moves what hangs from a bone by
/// the bone's length); its bone is in the `bone` extra.
pub const ATTACHMENT: &str = "attachment:";
/// Extra of an attachment node: the name of its bone.
pub const ATTACHMENT_BONE: &str = "bone";
/// The mesh node that holds the collision model.
pub const COLLISION: &str = "collision";
/// How many nodes of a model without bones carry the string, and how many
/// are tried. One is enough; the rest survive an edit that deletes it.
pub const MAX_COPIES: usize = 8;
/// The extension that holds skin families.
pub const VARIANTS: &str = "KHR_materials_variants";
/// Families past this are left out, by the writer and the reader: real
/// models have a few dozen at most, a hostile file could claim thousands
/// and multiply the materials of every primitive.
pub const MAX_VARIANTS: usize = 256;
/// Meters in one Source unit (an inch).
pub const METERS_PER_UNIT: f64 = 0.0254;
/// -90 degrees about X (x, y, z, w): Source's Z up to glTF's Y up.
pub const ROOT_ROTATION: [f32; 4] = [
    -std::f32::consts::FRAC_1_SQRT_2,
    0.0,
    0.0,
    std::f32::consts::FRAC_1_SQRT_2,
];

/// The variant of skin family `n`.
pub fn variant_name(n: usize) -> String {
    format!("skin{n}")
}

impl Units {
    /// Scale of the root node: one Source unit in the file's units.
    pub fn scale(self) -> f64 {
        match self {
            Units::Meters => METERS_PER_UNIT,
            Units::Source => 1.0,
        }
    }
}
