//! glTF materials, images and variants as Source materials: which names
//! they get, which skin families there are, and what each looks like.
//! Writing VMT and VTF files is the caller's.

mod families;
mod image;
mod look;
mod maps;
mod name;
mod slots;
mod table;
mod trim;

pub use image::Picture;
pub use look::{looks, Look, Map};
pub use name::clean;
pub use slots::Slots;
pub use table::Made;
