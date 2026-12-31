//! What is probably wrong with an animation, in numbers. Warnings, not
//! errors: some motions want them. Each stays quiet on the sequences of
//! real models, or says why in its own file.

mod deep;
mod ends;
mod even;
mod feet;
mod floor;
mod grip;
mod joint;
mod jump;
mod still;
mod view;

use serde::Serialize;

use crate::beats::round;
use crate::{Clip, Known};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    pub check: Check,
    /// Seconds, and the same as a frame.
    pub t: f64,
    pub frame: usize,
    pub bone: String,
    /// What the check measures, in `unit`.
    pub amount: f64,
    pub unit: &'static str,
    /// What it means and what to try.
    pub hint: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Check {
    /// Far more motion between two frames than before and after.
    Jump,
    /// A loop that does not end as it starts.
    LoopGap,
    /// All but a few bones come back.
    NotBack,
    /// A foot moves over the ground while it stands.
    FootSlide,
    /// Below the ground.
    Floor,
    /// A hand slips on what it holds.
    LostGrip,
    /// A part stays where it was while its group moves away.
    LeftBehind,
    /// An elbow or knee bends backwards.
    WrongBend,
    /// Turned further than in any sequence of the model.
    PastRange,
    /// A wrist twisted and bent for longer than in any sequence.
    BentWrist,
    /// A long turn at one speed.
    EvenSpeed,
    /// Nothing moves.
    Frozen,
    /// A view model leaves the picture.
    OutOfView,
    /// Fingers inside what they hold.
    Crossing,
}

/// Of one kind; the first ones say enough.
const MOST: usize = 6;

/// Everything found in `clip`. `own` is its number when it is one of the
/// model's sequences, which are then compared with the others only.
pub fn check(k: &Known, clip: &Clip, own: Option<usize>) -> Vec<Finding> {
    let all = [
        jump::jump,
        ends::loop_gap,
        ends::not_back,
        feet::slide,
        floor::floor,
        grip::lost,
        grip::left,
        joint::bend,
        joint::range,
        joint::wrist,
        even::even,
        still::frozen,
        view::out,
        deep::crossing,
    ];
    let mut out = Vec::new();
    for one in all {
        let mut found = one(k, clip, own);
        found.sort_by_key(|f| f.frame);
        found.truncate(MOST);
        out.extend(found);
    }
    out
}

/// A finding on bone `i` at `frame`.
fn found(
    (k, clip): (&Known, &Clip),
    check: Check,
    (i, frame): (usize, usize),
    (amount, unit): (f64, &'static str),
    hint: impl Into<String>,
) -> Finding {
    Finding {
        check,
        t: round(frame as f64 / clip.fps, 1e3),
        frame,
        bone: k.rig.bones[i].name.clone(),
        amount: round(amount, 100.0),
        unit,
        hint: hint.into(),
    }
}
