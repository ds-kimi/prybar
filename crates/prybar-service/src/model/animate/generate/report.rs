use super::{name, GenerateOptions, Provider};
use crate::model::animate::SequenceMade;
use crate::model::Failure;
use serde::Serialize;
use std::path::PathBuf;

/// The clips of one prompt.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Generated {
    pub prompt: String,
    /// What the specs call their sequence.
    pub name: String,
    pub seconds: f64,
    pub provider: Provider,
    /// Name and hash of the motion model.
    pub model: String,
    /// Words of the prompt it does not know: say them another way.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unknown_words: Vec<String>,
    /// With a model to put them on, the fewest findings first. That is no
    /// word on whether a clip shows what was asked for: look at them.
    pub clips: Vec<GeneratedClip>,
    /// The seed at which it stopped, and clips that did not go on the model.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub failures: Vec<Failure>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GeneratedClip {
    pub seed: u32,
    pub bvh: PathBuf,
    /// A spec with the clip as its `base`, to add to.
    pub spec: PathBuf,
    /// A strip of it on the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<PathBuf>,
    /// What it is on the model, with its `checks`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub made: Option<SequenceMade>,
}

impl Generated {
    /// With the names of all files, which are not there yet.
    pub fn new(o: &GenerateOptions, (seconds, seeds): (f64, u32)) -> Self {
        let name = o.name.clone().unwrap_or_else(|| name::of(&o.prompt));
        let clip = |seed: u32| {
            let file = |ext: &str| o.out.join(format!("{name}_s{seed}.{ext}"));
            GeneratedClip {
                seed,
                bvh: file("bvh"),
                spec: file("json"),
                picture: o.like.as_ref().map(|_| file("png")),
                made: None,
            }
        };
        Generated {
            prompt: o.prompt.clone(),
            clips: (o.seed..o.seed + seeds).map(clip).collect(),
            seconds,
            provider: o.provider,
            name,
            ..Self::default()
        }
    }
}
