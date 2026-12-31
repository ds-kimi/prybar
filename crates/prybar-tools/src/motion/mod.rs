//! A motion from a text prompt, made on this machine: a helper program
//! (`tools/motion`) runs the SprongMotion model. Both are optional.

mod clip;
mod find;
mod program;
mod run;

pub use find::{installed, model, named};
pub use program::{program, PROGRAM};
pub use run::{run, Ask, Made};

/// The model file. It is fetched only when asked for, by this address and
/// no other, and must have this checksum.
pub const FILE: &str = "SprongMotion-14M-v1.0-Q8_0.gguf";
pub const URL: &str = "https://huggingface.co/SegerEnd/SprongMotion-14M/resolve/f1c84bf0819fc408fd27187c3ecfd323e3e9412c/SprongMotion-14M-v1.0-Q8_0.gguf";
pub const BYTES: u64 = 33_337_824;
pub const SHA256: &str = "68fbd311a0d7d75f60508b35254171583c85880e7e124140457b57ac84c5de9d";

/// They go wherever the model file goes.
pub const LICENSE: &str = include_str!("../../../../tools/motion/model/LICENSE");
pub const NOTICE: &str = include_str!("../../../../tools/motion/model/NOTICE");
