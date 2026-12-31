use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value};

/// What to tell of a model.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum What {
    /// Bones with place, axes and likely role, limbs, loose parts that go together, hinges and slides, sequences.
    #[default]
    Rig,
    /// One `sequence` as a table: which part moves when and how far, who holds what, pauses, events.
    Beats,
    /// What is probably wrong with `sequence`, or with every one.
    Checks,
    /// The connected pieces of the mesh, numbered, with a picture: what bones can be given to when the model has too few.
    Pieces,
    /// The format of a spec for animate_model, with an example of every block. Needs no `model`.
    Format,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DescribeArgs {
    /// One model: an absolute path to a `.mdl` file, or `<absolute package path>:<inner path>` for a model inside a VPK/GMA/APK/HFS package. Needed for all but `format`.
    pub model: Option<String>,
    /// `rig` (default), `beats`, `checks`, `pieces` or `format`.
    #[serde(default)]
    pub what: What,
    /// Sequence name or index. For `beats` the one to read, for `checks` the only one to check, for `rig` the pose to place the bones in (bind pose when omitted).
    pub sequence: Option<String>,
    /// For `rig`: frame of the sequence. Default 0.
    pub frame: Option<f32>,
    /// For `rig`: only list sequences with this in their name or activity (any case), e.g. `reload`. At most 60 are listed.
    pub filter: Option<String>,
    /// For `rig`, `beats` and `pieces`: bones to add first, as `bones` of animate_model. `pieces` then draws them.
    pub bones: Option<Map<String, Value>>,
    /// For `rig`: count the sequences of the model's `$includemodel` files too. Default true.
    #[serde(default = "crate::params::yes")]
    pub with_includes: bool,
}
