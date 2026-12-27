//! What a model has besides bones and meshes: animations, shape keys,
//! attachments, collision, and what `like` brings back.

mod anims;
mod folder;
mod foreign;
mod hung;
mod keys;
mod like;
mod limits;
mod props;
mod qc;
mod shapes;

use std::sync::Arc;

use prybar_gltf::{export, Options};
use prybar_import::{import, Import, NoFiles};
use prybar_mdl::ir::ModelIr;

use super::support::File;

/// `ir` exported with everything a glTF can hold.
pub fn whole(ir: &ModelIr) -> File {
    let opts = Options {
        lods: true,
        all_sequences: true,
        physics: true,
        ..Options::default()
    };
    export(ir, &opts).into()
}

/// `file` read with `like` to fill the gaps.
pub fn merged(file: &File, like: &ModelIr) -> Import {
    let opts = prybar_import::Options {
        like: Some(Arc::new(like.clone())),
        ..Default::default()
    };
    import(&file.glb(), &mut NoFiles, &opts).unwrap()
}
