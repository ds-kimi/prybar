//! glTF 2.0 writer for parsed Source models.
//!
//! Geometry, skeleton and weights come from `prybar-scene`, the same code
//! the viewport and the renderer use, so all three agree. Vertex data is
//! written in Source model space (Z up, inches); one root node converts
//! it: -90 degrees about X turns Z up into glTF's Y up, and a scale of
//! 0.0254 turns inches into meters ([`Units::Source`] keeps inches for
//! people who re-import into Source tools). Skinned meshes are scene
//! roots, as glTF ignores their parents; the armature root carries the
//! conversion and the joints pass it on.
//!
//! Body groups: every choice of every body part is written as its own
//! node named `<body part>/<choice>`; glTF has no visibility flag, so
//! `extras.visible` marks the default choice (the first). With
//! [`Options::lods`] every LOD of every choice is a sibling node with a
//! `/lodN` suffix (N >= 1) and `extras.lod`.

mod buffer;
mod doc;
mod geometry;
mod material;
mod model;
mod skeleton;

pub use doc::Document;
pub use model::export;

/// Unit scale of the root node.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Units {
    /// Meters, Y up: what Blender, three.js and viewers expect.
    #[default]
    Meters,
    /// Inches, still Y up: Source's own scale.
    Source,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Options {
    pub units: Units,
    /// Write every LOD, not only LOD 0.
    pub lods: bool,
}
