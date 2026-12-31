use crate::params::{LookArgs, MotionArgs};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AnimateArgs {
    /// Model to animate: an absolute path to a `.mdl` file, or `<absolute package path>:<inner path>`. A sequence of a spec's name is replaced, everything else stays.
    pub model: String,
    /// Specs written here, one JSON object per sequence, in the format describe_rig gives with `what: "format"`. All go into the one model; a later one may use an earlier one as its `base`. The picture shows the last. At most 16 with `spec_files`.
    #[serde(default)]
    pub specs: Vec<Map<String, Value>>,
    /// Absolute paths of specs in JSON files, taken before `specs`.
    #[serde(default)]
    pub spec_files: Vec<String>,
    /// Bones to add to the model first, one JSON object `{"v": 1, "bones": [...]}` as under `bones` in the format: for a thing with too few, such as a cupboard whose door is not a bone. describe_rig with `what: "pieces"` shows what there is to take. With `bones` alone, without `specs`, the picture shows them at rest.
    pub bones: Option<Map<String, Value>>,
    /// Absolute output folder: the studiomdl project goes to `<out>/<model name>/`. Without it nothing is written, except pictures asked for by path.
    pub out: Option<String>,
    /// Run the game's studiomdl on the project. Needs `out` and `game`; writes the MDL into the game folder.
    #[serde(default)]
    pub compile: bool,
    /// Name of the configured game `compile` is for (see games_list).
    pub game: Option<String>,
    /// Also write the model with its sequences as `.glb`, for Blender. Needs `out`.
    #[serde(default)]
    pub glb: bool,
    /// Also write a Garry's Mod Lua example per sequence to `lua/` in the project: a weapon, an entity or a player gesture, by what the sequence is for. Needs `out`. Not run in the game.
    #[serde(default)]
    pub lua: bool,
    /// Replace a QC or Lua example in `out` that was changed by hand, or that has sequences this call does not make. Needs `confirm`.
    #[serde(default)]
    pub overwrite: bool,
    /// Must be `true` with `overwrite`, which loses them. Ask the user first.
    #[serde(default)]
    pub confirm: bool,
    /// Also return the last sequence as a table, like describe_rig with `what: "beats"`.
    #[serde(default)]
    pub beats: bool,
    /// A second model in the same picture, in the same place: the rope in the hands, the weapon in the fist. Give each its own call to write it.
    pub other: Option<OtherArgs>,
    /// How to draw it; `{}` is a strip of 12 moments. Without `out` there is always a picture, with `out` only when this is given.
    pub preview: Option<PreviewArgs>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PreviewArgs {
    /// Absolute path of a PNG to write the picture to as well.
    pub file: Option<String>,
    #[serde(flatten)]
    pub look: LookArgs,
    #[serde(flatten)]
    pub motion: MotionArgs,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct OtherArgs {
    /// An absolute path to a `.mdl` file, or `<absolute package path>:<inner path>`. Its bones are called `other:...` in the picture.
    pub model: String,
    /// What it does meanwhile: a spec for it, with the same `seconds`. Without one its bones with the names of bones of `model` go with them, as the game puts a weapon in a hand.
    pub spec: Option<Map<String, Value>>,
}
