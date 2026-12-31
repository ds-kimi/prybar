use schemars::JsonSchema;
use serde::Deserialize;

fn seed() -> u32 {
    1
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GenerateArgs {
    /// What a person does, in plain English: "a person waves with the right hand". One simple action works best.
    pub prompt: String,
    /// `local` (default, SprongMotion) or `kimodo` (one the user built) on this machine; `uthana` or `meshy`: online, for the user's own key and money. Use those only when the user asks for them.
    pub provider: Option<String>,
    /// Length: 0.5 to 10 seconds, 4 to 10 for uthana, 2 to 10 in steps of 0.5 for meshy. 3 by default, 4 for uthana.
    pub seconds: Option<f64>,
    /// How many clips to make, 1 to 16. 4 by default, 1 with another provider than `local`. Each seed gives another one.
    pub seeds: Option<u32>,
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
    /// Must be `true` with `overwrite`, and to send anything to `uthana` or `meshy`. Without it the error says what would be sent and the price: show that to the user, and set this only after they agree.
    #[serde(default)]
    pub confirm: bool,
}
