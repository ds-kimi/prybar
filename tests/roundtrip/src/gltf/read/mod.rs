//! Just enough of a glTF reader to check one: written apart from the
//! exporter and importer, so a shared mistake cannot hide.

mod accessor;
mod clip;
mod file;
mod nodes;
mod piece;
mod scene;
mod vertex;

pub use clip::{Clip, Track};
pub use file::Glb;
pub use nodes::{name, roots};
pub use piece::Piece;
pub use scene::{Joint, Scene};
pub use vertex::Vertex;
