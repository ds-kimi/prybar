//! Motion files (`.bvh`): a skeleton with one turn per joint and frame, as
//! motion capture and text-to-motion models write them.

mod lines;
mod motion;
mod pose;
mod tree;

use crate::{Error, MAX_BYTES};
use lines::Lines;

/// A file as it is: its own units and axes, joints in the order written, so
/// parents come first.
#[derive(Debug, Clone, PartialEq)]
pub struct Bvh {
    pub joints: Vec<Joint>,
    /// Seconds from one frame to the next.
    pub step: f64,
    /// All channels of all joints, frame after frame.
    pub(crate) values: Vec<f32>,
    pub(crate) width: usize,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    pub offset: [f64; 3],
    /// Turns are done in this order.
    pub(crate) channels: Vec<Channel>,
    /// Where its first channel is in a frame.
    pub(crate) first: usize,
}

/// An axis, 0 to 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Channel {
    Move(usize),
    Turn(usize),
}

impl Bvh {
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > MAX_BYTES {
            return Err(Error::Limit("The BVH file is over 16 MiB".into()));
        }
        let text = String::from_utf8_lossy(bytes);
        let mut lines = Lines::new(&text);
        // Some editors put a mark in front of the text.
        let first = lines.next("HIERARCHY")?.trim_start_matches('\u{feff}');
        if !first.eq_ignore_ascii_case("HIERARCHY") {
            return Err(lines.broken("this is no BVH file, it does not start with HIERARCHY"));
        }
        let (joints, width) = tree::read(&mut lines)?;
        let (step, values) = motion::read(&mut lines, width)?;
        Ok(Bvh {
            joints,
            step,
            values,
            width,
        })
    }

    pub fn frames(&self) -> usize {
        self.values.len() / self.width
    }
}
