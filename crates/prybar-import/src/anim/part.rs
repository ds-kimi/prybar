use std::collections::HashMap;

use glam::{DMat4, DQuat};

use super::track::Track;
use crate::read::Doc;
use crate::space::local;

/// What a channel moves on its node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    Move,
    Turn,
    Scale,
}

impl Part {
    /// By glTF's name for it.
    pub fn named(path: &str) -> Option<Self> {
        Some(match path {
            "translation" => Part::Move,
            "rotation" => Part::Turn,
            "scale" => Part::Scale,
            _ => return None,
        })
    }
}

pub type Tracks<'a> = HashMap<(usize, Part), Track<'a>>;

/// Node `i` to its parent, its channels read at `t`.
pub fn posed(doc: &Doc, i: usize, tracks: &Tracks<'_>, t: f64) -> DMat4 {
    let rest = local(&doc.gltf.nodes[i]);
    let at = |part: Part| tracks.get(&(i, part)).and_then(|track| track.at(t));
    let (moved, turn, scale) = (at(Part::Move), at(Part::Turn), at(Part::Scale));
    if moved.is_none() && turn.is_none() && scale.is_none() {
        return rest;
    }
    let (size, rotation, place) = rest.to_scale_rotation_translation();
    DMat4::from_scale_rotation_translation(
        scale.map_or(size, |v| v.truncate()),
        turn.map_or(rotation, DQuat::from_vec4),
        moved.map_or(place, |v| v.truncate()),
    )
}
