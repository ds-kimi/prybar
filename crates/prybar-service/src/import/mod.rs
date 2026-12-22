//! A model made or edited in another tool, on its way to a Source model.
//! `prybar-import` reads the file; what touches the disk is here.

mod files;
mod materials;

pub use files::Folder;
pub use materials::{
    write_materials, MaterialsReport, Status, Target, WrittenMaterial, WrittenTexture,
};
