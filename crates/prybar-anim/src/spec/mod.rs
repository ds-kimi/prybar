//! What an animation should do, as a person or an agent writes it (JSON).
//!
//! Units are Source units, seconds and degrees. The axes are those
//! `render --ruler` and `measure` show.

mod axis;
mod check;
mod ease;
mod event;
mod follow;
mod key;
mod limb;
mod near;
mod read;
mod turns;

pub use axis::Axis;
pub use ease::Ease;
pub use event::Event;
pub use follow::{Follow, Keep};
pub use key::{Face, Key, Turn};
pub use limb::{Chain, Hand, Like, Pin, Reach, Shape, Start};
pub(crate) use near::{explain, hint};

use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::bvh::Bvh;

/// The only version there is.
pub const VERSION: u32 = 1;

/// The format with an example of every block, as JSON.
pub const SCHEMA: &str = include_str!("schema.json");

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spec {
    pub name: String,
    /// Length. Only a base that is a whole sequence gives one itself.
    pub seconds: Option<f64>,
    /// The base sequence's rate, else 30, when absent.
    pub fps: Option<f64>,
    /// Ends as it starts.
    pub looping: bool,
    /// What moves when nothing else is asked: the bind pose when absent.
    pub base: Option<Base>,
    /// Short names for bones, to use everywhere below.
    pub names: BTreeMap<String, String>,
    pub follow: Vec<Follow>,
    pub keys: Vec<Key>,
    pub reach: Vec<Reach>,
    pub hand: Vec<Hand>,
    pub chain: Vec<Chain>,
    pub end: End,
    /// Absent: those of the sequence it replaces.
    pub events: Option<Vec<Event>>,
    pub activity: Option<String>,
    /// Seconds in which the game blends from and to other sequences.
    pub fade_in: Option<f64>,
    pub fade_out: Option<f64>,
    /// How much of each bone the game takes from this sequence, 0 to 1, for
    /// one that plays over others. A bone not named goes with its parent.
    pub weights: BTreeMap<String, f64>,
}

/// A sequence of the model: one still `frame`, or all of it. Or a motion
/// file.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Base {
    #[serde(default)]
    pub sequence: String,
    /// Instead of a sequence: the path of a BVH file. [`Spec`] is only text,
    /// so whoever has the disk reads it into `clip`.
    pub bvh: Option<String>,
    #[serde(skip)]
    pub clip: Option<Arc<Bvh>>,
    /// The part of the file, in its seconds.
    pub from: Option<f64>,
    pub till: Option<f64>,
    /// Joints of the file and the bones they move, where names do not tell;
    /// `null` for a joint that is to move nothing.
    #[serde(default)]
    pub map: BTreeMap<String, Option<String>>,
    /// Takes the way over the ground off.
    #[serde(default)]
    pub in_place: bool,
    pub frame: Option<f64>,
    /// Plays the whole sequence this many times faster.
    pub speed: Option<f64>,
    /// Plays the whole sequence in exactly the length of the animation.
    #[serde(default)]
    pub fit: bool,
}

/// What happens after the last key.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum End {
    /// Everything stays where its last key put it.
    #[default]
    Stay,
    /// Everything is back in the base pose at the end.
    Base,
}
