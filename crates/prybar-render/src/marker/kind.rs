use std::str::FromStr;

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Given by the caller.
    Mark,
    Attachment,
    /// The model's 0,0,0.
    Origin,
    Bone,
    Hitbox,
    /// `$bbox`, the movement hull.
    Hull,
    /// `$eyeposition`.
    Eye,
    /// `$illumposition`, where the model's light is sampled.
    Illum,
}

const NAMES: [(&str, Kind); 7] = [
    ("attachments", Kind::Attachment),
    ("origin", Kind::Origin),
    ("bones", Kind::Bone),
    ("hitboxes", Kind::Hitbox),
    ("hull", Kind::Hull),
    ("eye", Kind::Eye),
    ("illum", Kind::Illum),
];

impl Kind {
    /// Every kind a model itself can have.
    pub const ALL: [Kind; 7] = [
        Kind::Attachment,
        Kind::Origin,
        Kind::Bone,
        Kind::Hitbox,
        Kind::Hull,
        Kind::Eye,
        Kind::Illum,
    ];
}

impl FromStr for Kind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let t = s.trim().to_ascii_lowercase();
        let found = NAMES
            .iter()
            .find(|(n, _)| *n == t || n.strip_suffix('s') == Some(&t));
        found.map(|(_, k)| *k).ok_or_else(|| {
            format!("Show `{s}`: use attachments, origin, bones, hitboxes, hull, eye, illum or all")
        })
    }
}
