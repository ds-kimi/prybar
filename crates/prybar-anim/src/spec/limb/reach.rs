use serde::Deserialize;

use crate::spec::turns::turns;
use crate::spec::{Ease, Face, Turn};

/// The end of a limb goes to a place, and the bones above it bend so it
/// gets there. With nothing but `bone` it stays where it is, however the
/// rest moves: a planted foot, a hand on what it holds.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reach {
    /// The end: a hand, a foot, the tip of a crane.
    pub bone: String,
    /// The first bone that bends. The second above `bone` when absent, not
    /// counting those that only share a turn.
    pub root: Option<String>,
    /// A bone or an attachment that carries the place, or `model`, which it
    /// is when absent.
    pub to: Option<String>,
    /// The place in the axes of `to`.
    pub at: Option<[f64; 3]>,
    /// The place and direction it has on `to` in another sequence, or had
    /// earlier in this one.
    pub like: Option<Like>,
    /// Units from there, or from where it is, in the axes of `to`.
    #[serde(rename = "move")]
    pub by: Option<[f64; 3]>,
    /// Where axes of the bone point, in the axes of `to`, instead of how it
    /// was turned: the first exactly, the second as near as that leaves it.
    #[serde(default)]
    pub face: Vec<Face>,
    /// Turned from there, in the axes of `to`.
    #[serde(default, deserialize_with = "turns")]
    pub turn: Vec<Turn>,
    /// What gets to `at` instead of the bone itself, in its own axes: a
    /// palm, the tip of a blade.
    pub point: Option<[f64; 3]>,
    /// Places on the way there, in the axes of `to`.
    #[serde(default)]
    pub through: Vec<[f64; 3]>,
    /// Degrees the elbow or knee is turned around the line from the first
    /// bone to the end.
    #[serde(default)]
    pub roll: f64,
    /// When it is there. The start when absent.
    pub from: Option<f64>,
    /// When it lets go. Until the next one of this bone when absent.
    pub till: Option<f64>,
    /// Seconds it takes to get there before `from`, and back after `till`.
    pub blend: Option<f64>,
    #[serde(default)]
    pub ease: Ease,
}

/// One moment of a sequence of the model, or of the animation itself when
/// none is named.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Like {
    pub sequence: Option<String>,
    pub frame: Option<f64>,
    /// Seconds instead of a frame.
    pub t: Option<f64>,
}
