//! Where models come from: files on disk, folders, wildcards, or entries
//! inside a package (`pak_dir.vpk:models/foo.mdl`).

mod expand;
mod files;
mod groups;
mod model_ref;
mod origin;
mod packed;
mod whole;
mod wildcard;

pub use expand::{expand, Batch};
pub(crate) use files::files;
pub(crate) use groups::is_group;
pub use model_ref::ModelRef;
pub use origin::Origin;
pub use packed::mdl_stem;
pub(crate) use whole::is_data_archive;
pub(crate) use wildcard::has_wildcard;
pub use wildcard::matches;
