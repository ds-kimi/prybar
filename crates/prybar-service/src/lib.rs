//! The operations behind every `prybar` command and MCP tool. Front ends
//! only parse arguments and print; everything here returns serializable
//! reports so both can hand agents the same JSON.

pub mod deps;
mod error;
pub mod find;
pub mod import;
pub mod model;
pub mod ops;
pub mod package;
pub mod privacy;
pub mod skin;
pub mod source;
pub mod texture;
pub mod tools;
pub mod workshop;

pub use error::{ExitCode, ServiceError};
pub use prybar_io::is_local;

pub type Result<T> = std::result::Result<T, ServiceError>;
