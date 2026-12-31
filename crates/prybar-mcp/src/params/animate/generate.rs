use schemars::JsonSchema;
use serde::Deserialize;

fn seconds() -> f64 {
    3.0
}

fn seeds() -> u32 {
    4
}

fn seed() -> u32 {
    1
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GenerateArgs {
    /// What a person does, in plain English: "a person waves with the right hand". One simple action works best.
    pub prompt: String,
    /// Length, 0.5 to 10 seconds; 3 by default.
    #[serde(default = "seconds")]
    pub seconds: f64,
    /// How many clips to make, 1 to 16; 4 by default. Each seed gives another one.
    #[serde(default = "seeds")]
    pub seeds: u32,
    /// The first seed, 1 by default. The same seed and prompt give the same clip.
    #[serde(default = "seed")]
    pub seed: u32,
    /// Places to pass on the ground, `[left, forward]` in metres from where it starts, two or more.
    #[serde(default)]
    pub path: Vec<[f64; 2]>,
    /// Model with two legs to put the clips on: an absolute path to a `.mdl` file, or `<absolute package path>:<inner path>`. Without it they are only written, not checked or drawn.
    pub model: Option<String>,
    /// Absolute output folder.
    pub out: String,
    /// Name of the sequence and the files (a-z, 0-9, _); from the prompt by default.
    pub name: Option<String>,
    /// Replace files of the same names. Needs `confirm`.
    #[serde(default)]
    pub overwrite: bool,
    /// Must be `true` with `overwrite`. Ask the user first.
    #[serde(default)]
    pub confirm: bool,
}
