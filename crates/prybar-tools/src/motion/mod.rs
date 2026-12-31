//! A motion from a text prompt. By default it is made on this machine: a
//! helper program (`tools/motion`) runs the SprongMotion model. Others are
//! optional: a Kimodo the user built, and services with the user's own key.

mod clip;
mod find;
mod kimodo;
mod local;
mod online;
mod program;

pub use find::{installed, model, named};
pub use kimodo::Kimodo;
pub use local::Local;
pub use online::{Key, Meshy, Uthana};
pub use program::{program, PROGRAM};

use serde::Deserialize;

use crate::ToolError;

/// Something that turns a prompt into a clip. `tell` hears how it goes when
/// that takes minutes.
pub trait Provider {
    fn make(&self, ask: &Ask, tell: &dyn Fn(&str)) -> Result<Made, ToolError>;
}

/// One clip to make.
#[derive(Debug, Clone, Default)]
pub struct Ask<'a> {
    pub prompt: &'a str,
    pub seconds: f64,
    pub seed: u32,
    /// Places to pass, metres to the left and forward; none is free.
    pub path: &'a [[f64; 2]],
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Made {
    /// A BVH file, not looked at yet.
    #[serde(skip)]
    pub bvh: Vec<u8>,
    /// Name and hash: the same one gives the same clip for the same seed.
    pub model: String,
    /// Words of the prompt the model does not know.
    #[serde(default)]
    pub unknown_words: Vec<String>,
}

/// The model file. It is fetched only when asked for, by this address and
/// no other, and must have this checksum.
pub const FILE: &str = "SprongMotion-14M-v1.0-Q8_0.gguf";
pub const URL: &str = "https://huggingface.co/SegerEnd/SprongMotion-14M/resolve/f1c84bf0819fc408fd27187c3ecfd323e3e9412c/SprongMotion-14M-v1.0-Q8_0.gguf";
pub const BYTES: u64 = 33_337_824;
pub const SHA256: &str = "68fbd311a0d7d75f60508b35254171583c85880e7e124140457b57ac84c5de9d";

/// They go wherever the model file goes.
pub const LICENSE: &str = include_str!("../../../../tools/motion/model/LICENSE");
pub const NOTICE: &str = include_str!("../../../../tools/motion/model/NOTICE");
