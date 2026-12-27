use std::collections::HashMap;

use glam::{DMat4, DQuat, DVec3};

use super::track::Track;
use crate::read::Node;
use crate::space::local;

/// What a channel moves on its node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// The channels of one node, by [`Part`].
pub type Own<'a> = [Option<Track<'a>>; 3];

/// The channels of one animation, by node.
pub type Tracks<'a> = HashMap<usize, Own<'a>>;

/// A node as the file shows it, taken apart once for all frames.
pub struct Rest {
    whole: DMat4,
    size: DVec3,
    turn: DQuat,
    place: DVec3,
}

impl Rest {
    pub fn of(node: &Node) -> Self {
        let whole = local(node);
        let (size, turn, place) = whole.to_scale_rotation_translation();
        Rest {
            whole,
            size,
            turn,
            place,
        }
    }

    /// The node to its parent, its channels read at `t`.
    pub fn posed(&self, own: Option<&Own<'_>>, t: f64) -> DMat4 {
        let Some(own) = own else {
            return self.whole;
        };
        let at = |part: Part| own[part as usize].as_ref()?.at(t);
        let (moved, turn, scale) = (at(Part::Move), at(Part::Turn), at(Part::Scale));
        if moved.is_none() && turn.is_none() && scale.is_none() {
            return self.whole;
        }
        DMat4::from_scale_rotation_translation(
            scale.map_or(self.size, |v| v.truncate()),
            turn.map_or(self.turn, DQuat::from_vec4),
            moved.map_or(self.place, |v| v.truncate()),
        )
    }
}
