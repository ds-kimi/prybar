mod check;

use serde::Deserialize;

use crate::spec::{explain, Axis};
use crate::{Error, MAX_BONES, MAX_BYTES};

/// Which parts of a model get bones, as a person or an agent writes it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BonesSpec {
    pub v: u32,
    pub bones: Vec<NewBone>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewBone {
    pub name: String,
    /// The bone it hangs on, also one made before it; else the one that
    /// moves most of what it takes.
    pub parent: Option<String>,
    /// What it moves: everything one of these names. All of the mesh when
    /// empty.
    #[serde(default)]
    pub take: Vec<Take>,
    /// What it turns around, in the model.
    pub pivot: Option<[f64; 3]>,
    /// Instead: these sides of the box around what it takes, such as `-x`
    /// and `-y` for an upright edge. The middle when neither is given.
    #[serde(default)]
    pub edge: Vec<Axis>,
    /// A row of this many bones, named with a number behind.
    pub chain: Option<usize>,
    /// Which way the row goes. Along the longest side of the box when
    /// absent, down when that is z.
    pub axis: Option<Axis>,
    /// Attachments that go with it.
    #[serde(default)]
    pub attachments: Vec<String>,
}

/// Vertices for which everything given here is true.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Take {
    /// Connected pieces by their number.
    pub pieces: Option<Vec<usize>>,
    pub material: Option<String>,
    /// Body part, and choice of a body part.
    pub part: Option<String>,
    pub model: Option<String>,
    /// Two opposite corners.
    #[serde(rename = "box")]
    pub within: Option<[[f64; 3]; 2]>,
}

impl BonesSpec {
    /// Reads and checks a spec. Whether the model has what it names is
    /// only known when the bones are added.
    pub fn parse(json: &[u8]) -> Result<Self, Error> {
        if json.len() > MAX_BYTES {
            return Err(Error::Limit("The spec is over 16 MiB".into()));
        }
        let broken = |e| Error::spec("bones spec", explain(&e));
        let spec: Self = serde_json::from_slice(json).map_err(broken)?;
        if spec.v != crate::spec::VERSION {
            let why = format!(
                "version {} is not known, only {}",
                spec.v,
                crate::spec::VERSION
            );
            return Err(Error::spec("v", why));
        }
        if !(1..=MAX_BONES).contains(&spec.bones.len()) {
            return Err(Error::spec(
                "bones",
                format!("needs 1 to {MAX_BONES} entries"),
            ));
        }
        for (i, b) in spec.bones.iter().enumerate() {
            check::check(&format!("bones[{i}]"), b)?;
        }
        Ok(spec)
    }
}
