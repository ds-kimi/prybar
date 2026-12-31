//! One `#[tool_router]` block per area, merged in `server`: a single
//! block would hold every tool in one file.

mod animate;
mod check;
mod compile;
mod config;
mod download;
mod external;
mod import;
mod model;
mod package;
mod scene;
mod texture;
mod update;
mod workshop;

pub use update::{background_check, update_notice};
