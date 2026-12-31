//! Model inspect and decompile.

mod animate;
mod batch;
mod export;
mod geometry;
mod goldsrc;
mod include;
mod included;
mod inspect;
mod load;
mod measure;
mod open;
mod render;
mod report;
mod write;

pub use animate::{
    beats, beats_text, checked, drawn, generate, make as animate, motion_ready, motion_setup,
    parts, preview, rig, AddedBones, AnimateOptions, Animated, Beside, Checked, Finding, Found,
    GenerateOptions, Generated, GeneratedClip, MotionProvider, MotionSetup, Parts, Previewed, Rig,
    SequenceMade, SpecInput, Told, ANIMATE_SCHEMA, PREVIEW_CELLS,
};
pub(crate) use batch::{cancelled, failure, place, Placed};
pub use batch::{decompile, CANCELLED};
pub use export::{export, ExportFormat, ExportOptions, ExportReport, ExportedModel};
pub use include::{game_path as include_path, IncludedFile};
pub(crate) use included::shared;
pub use inspect::inspect;
pub use load::load;
pub use measure::{measure, MeasureOptions};
pub use open::open;
pub use prybar_gltf::{Options as GltfOptions, Units as GltfUnits};
pub use prybar_render::{Marker, Measured, Trail};
pub use render::{
    background, render, render_to, save_png, MotionOptions, RenderOptions, Rendered, RenderedFile,
    BACKDROP,
};
pub use report::{DecompileOptions, DecompileReport, Failure, ModelReport};
pub use write::write_model;
pub(crate) use write::{model_files, put, replace};
