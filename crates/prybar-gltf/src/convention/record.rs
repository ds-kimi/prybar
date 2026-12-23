use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Units;

/// Raised when a reader of an older version would misread the string.
pub const RECORD_VERSION: u32 = 1;
/// Far above a player model with every included sequence (about 60 KiB);
/// the string is parsed whole, so a hostile one is refused first.
const MAX_BYTES: usize = 4 << 20;
/// Far above any model; readers build tables of every choice's names.
const MAX_CHOICES: usize = 4096;
/// Longest name of a node, mesh or material: Source stops far earlier,
/// and names are copied into every table and message.
pub const MAX_NAME: usize = 512;

/// What the export knows and glTF has no place for. Stored as one JSON
/// string because Blender turns nested extras into Python text but
/// keeps a string byte for byte.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub v: u32,
    pub units: Units,
    /// `$modelname`, relative to `models/`.
    pub modelname: String,
    pub material_dirs: Vec<String>,
    /// Bone names in model order, which Blender does not keep.
    pub bones: Vec<String>,
    pub body_parts: Vec<RecordedPart>,
    /// Switch point per LOD level, LOD 0 first.
    pub lods: Vec<f32>,
    pub surface_prop: String,
    /// `STUDIOHDR_FLAGS_*`.
    pub flags: i32,
    /// `$illumposition` and `$eyeposition`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub illum_position: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eye_position: Option<[f32; 3]>,
    /// The exported sequences only.
    pub sequences: Vec<RecordedSequence>,
    pub include_models: Vec<String>,
    /// In model order, which the engine's attachment numbers follow.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<RecordedAttachment>,
    /// `$mass`, when the file holds the collision model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mass: Option<f32>,
    /// Texture paths by material name.
    pub materials: BTreeMap<String, MaterialPaths>,
}

/// A body group and its choices, as the node names spell them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordedPart {
    pub name: String,
    pub choices: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordedAttachment {
    pub name: String,
    pub bone: String,
    /// `ATTACHMENT_FLAG_*`.
    #[serde(skip_serializing_if = "is_zero")]
    pub flags: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordedSequence {
    pub name: String,
    pub fps: f32,
    pub frames: usize,
    pub flags: i32,
    /// Of its animation: a delta one was exported on the bind pose.
    #[serde(skip_serializing_if = "is_zero")]
    pub anim_flags: i32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub activity: String,
    pub activity_weight: i32,
    /// Game path of the `$includemodel` it came from; empty for the
    /// model's own.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub include: String,
}

/// `$basetexture` and `$bumpmap`, as [`crate::MaterialInfo`] holds them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MaterialPaths {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bump: Option<String>,
}

fn is_zero(flags: &i32) -> bool {
    *flags == 0
}

impl Record {
    pub fn to_text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    fn check(&self) -> Result<(), String> {
        let choices = self.body_parts.iter().flat_map(|p| &p.choices);
        let parts = self.body_parts.iter().map(|p| &p.name);
        if choices.clone().count() > MAX_CHOICES {
            return Err(format!("it lists over {MAX_CHOICES} body group choices"));
        }
        let mut names = choices.chain(parts).chain(&self.bones);
        if names.any(|n| n.len() > MAX_NAME) {
            return Err(format!("a name in it is over {MAX_NAME} bytes"));
        }
        Ok(())
    }

    /// Reads a string back. The file is untrusted: anything too large,
    /// malformed or of another version is refused with the reason.
    pub fn parse(text: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Version {
            v: u32,
        }
        if text.len() > MAX_BYTES {
            return Err(format!("it is over {} MiB", MAX_BYTES >> 20));
        }
        let Version { v } = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if v != RECORD_VERSION {
            return Err(format!(
                "it is version {v}, this prybar reads version {RECORD_VERSION}"
            ));
        }
        let mut record: Record = serde_json::from_str(text).map_err(|e| e.to_string())?;
        record.check()?;
        let rates = record.sequences.iter_mut().map(|s| &mut s.fps);
        let points = [&mut record.illum_position, &mut record.eye_position];
        let points = points.into_iter().flatten().flatten();
        let all = record.lods.iter_mut().chain(rates).chain(points);
        // A number past f32's range is read as infinity.
        for x in all.chain(&mut record.mass) {
            *x = if x.is_finite() { *x } else { 0.0 };
        }
        Ok(record)
    }
}
