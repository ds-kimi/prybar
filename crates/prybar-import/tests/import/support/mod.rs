mod build;
mod edit;
mod models;
mod raw;
mod same;
mod shape;

pub use build::File;
pub use edit::{add_joint, drop_unused, reorder_joints, strip_extras, under_armature};
pub use models::{prop, rig};
pub use same::same_bones;
pub use shape::same;

use prybar_import::{import, Error, Import, NoFiles, Options};

pub fn read(file: &File) -> Result<Import, Error> {
    let opts = Options {
        stem: "file".into(),
        ..Options::default()
    };
    import(&file.glb(), &mut NoFiles, &opts)
}
