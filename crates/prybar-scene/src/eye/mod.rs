//! Eyes. Source's `Eyes` and `EyeRefract` shaders do not put the iris on
//! the mesh's UVs: they project it from the front of the eyeball, by the
//! eyeball record of the MDL. Nothing outside the engine does that, so
//! the iris is painted into the texture the mesh's own UVs show.

mod faces;
mod lens;
mod paint;
mod picture;
#[cfg(test)]
mod tests;

pub use faces::{faces, Corner};
pub use paint::paint;
pub use picture::Picture;
