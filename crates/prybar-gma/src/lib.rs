//! Garry's Mod addon archives (GMA v3): read, extract and pack with the
//! game's file whitelist enforced.

mod error;
mod extract;
mod format;
mod gma;
mod index;
mod legacy;
mod pack;
mod stream;

pub use error::{Error, Result};
pub use extract::{extract_all, extract_one};
pub use format::{Entry, Header};
pub use gma::Gma;
pub use index::read_entries;
pub use legacy::workshop_bytes;
pub use pack::{is_whitelisted, pack, rejection, scan, AddonJson};
pub use stream::extract_file;
