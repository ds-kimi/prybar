use super::{found, Check, Finding};
use crate::beats::off;
use crate::{Clip, Known};

/// Seconds after which a clip without any motion looks broken.
const LONG: f64 = 0.5;

/// Not for the model's own sequences: many of them are one pose.
pub fn frozen(k: &Known, clip: &Clip, own: Option<usize>) -> Vec<Finding> {
    let first = clip.world.first();
    let still = first.is_some_and(|a| {
        let same = |f: &Vec<_>| {
            a.iter()
                .zip(f)
                .all(|(a, b)| off(a, b).0 < 0.02 && off(a, b).1 < 0.2)
        };
        clip.world.iter().all(same)
    });
    if own.is_some() || !still || clip.seconds() < LONG {
        return Vec::new();
    }
    let hint = "nothing moves in the whole clip: it has no keys, or they are all the same";
    let length = (clip.seconds(), "seconds");
    vec![found((k, clip), Check::Frozen, (0, 0), length, hint)]
}
