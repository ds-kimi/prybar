//! Just enough of a glTF reader to check one: written apart from the
//! exporter and importer, so a shared mistake cannot hide.

mod accessor;
mod clip;
mod file;
mod nodes;
mod piece;
mod scene;
mod skins;
mod track;
mod vertex;

pub use clip::Clip;
pub use file::{at, Glb};
pub use nodes::{name, roots};
pub use piece::Piece;
pub use scene::{Joint, Scene};
pub use track::Track;
pub use vertex::Vertex;
