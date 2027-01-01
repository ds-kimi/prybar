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
//!
//! Materials: `$basetexture` is the base color, `$bumpmap` the normal
//! map (green flipped, DirectX to OpenGL), `$alphatest` / `$translucent`
//! the alpha mode, `$nocull` double-sided; textures are embedded as PNG.
//! `$iris` of an eye shader is painted into the eye's base color where the
//! engine projects it, looking ahead ([`prybar_scene::eye`]).
//! Skin families become `KHR_materials_variants` (`skin0`, `skin1`, ...).
//! Anything missing is drawn with a pink and black checker and noted.
//!
//! Animations: one per sequence (its first animation), a translation
//! and rotation channel per bone keyed at every stored frame, linear,
//! sampled through `prybar-scene`. Delta sequences are left out unless
//! [`Options::all_sequences`]. Flexes: one morph target per flex desc
//! on meshes that have flexes, names in `mesh.extras.targetNames`.
//!
//! Attachments: empties `attachment:<name>` under the armature, in model
//! space, their bone's name in `extras.bone`. With [`Options::physics`]
//! the collision model is the mesh `collision`, each solid bound to its
//! bone.
//!
//! `extras.prybar` on the armature (or on the first mesh nodes without one) is
//! a JSON string with what glTF cannot hold, for `prybar-import`; see
//! [`convention::Record`].

mod anim;
mod buffer;
pub mod convention;
mod doc;
mod geometry;
mod material;
mod model;
mod morph;
mod skeleton;

pub use doc::Document;
pub use geometry::weights;
pub use material::{checker_png, Alpha, Iris, MaterialInfo, NoTextures, Textures};
pub use model::{attachment_labels, export_with, labels, switches};

use serde::{Deserialize, Serialize};

/// [`export_with`] without a texture lookup: every material is the
/// missing checker. For tests and callers that only want geometry.
pub fn export(ir: &prybar_mdl::ir::ModelIr, opts: &Options) -> Document {
    export_with(ir, opts, &mut NoTextures)
}

/// Unit scale of the root node.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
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
    /// Leave sequences out.
    pub no_animations: bool,
    /// Keep delta (additive) sequences: their offsets are shown on the
    /// bind pose (a delta sequence over a plain animation plays as is).
    pub all_sequences: bool,
    /// Write the collision model as the mesh `collision`. glTF cannot hide
    /// a node, so it covers the model in every viewer.
    pub physics: bool,
    /// `(game path, sequence count)` of each `$includemodel` merged into
    /// the model, in order. The IR does not say where a sequence came
    /// from; an import needs it to leave the shared ones where they are.
    pub included: Vec<(String, usize)>,
}
