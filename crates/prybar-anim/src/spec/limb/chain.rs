use serde::Deserialize;

/// Bones in a row that hang, swing and lag behind: a rope, a chain, a
/// cable, a tail, a strap, an antenna.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chain {
    /// In order, from one end to the other. Instead of `from` and `to`.
    #[serde(default)]
    pub bones: Vec<String>,
    /// The first and the last of a row of parents and children.
    pub from: Option<String>,
    pub to: Option<String>,
    /// What does not hang free. The first bone, in its own place, when
    /// absent; an empty list lets all of it fall.
    pub pins: Option<Vec<Pin>>,
    /// Times that of the game. 1 for what hangs, 0 for what is stiff.
    pub gravity: Option<f64>,
    /// How much it springs back to its own pose, 0 (a rope) to 1 (a rod).
    #[serde(default)]
    pub stiffness: f64,
    /// How soon it comes to rest, 0 to 1.
    pub damping: Option<f64>,
    /// Height in the model it cannot fall below.
    pub floor: Option<f64>,
    #[serde(default)]
    pub start: Start,
}

/// Holds one bone of a chain in a place.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub bone: String,
    /// What holds it: a bone or `model`. Its own pose and keys when absent.
    pub to: Option<String>,
    /// The place in the axes of `to`. Where it is when it is taken, when
    /// absent.
    pub at: Option<[f64; 3]>,
    pub from: Option<f64>,
    pub till: Option<f64>,
    /// Seconds in which it comes to its place after `from`.
    pub blend: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Start {
    /// It has hung there for a while.
    #[default]
    Rest,
    /// In its own pose, from which it falls.
    Base,
}
