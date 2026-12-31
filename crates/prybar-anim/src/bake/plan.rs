use prybar_mdl::ir::{Bone, ModelIr};

use super::base::Base;
use super::chain::{self, Chain};
use super::hold::Taken;
use super::key::{tracks, Track};
use super::names::Names;
use super::reach::{self, Limb};
use super::settle::Closing;
use super::shape::{self, Fingers};
use crate::spec::End;
use crate::{Error, Spec, MAX_FPS, MAX_FRAMES, MAX_SECONDS};

const DEFAULT_FPS: f64 = 30.0;

/// A spec with every name found and every end closed.
pub struct Plan<'a> {
    pub bones: &'a [Bone],
    pub base: Base<'a>,
    pub length: Length,
    pub tracks: Vec<Track>,
    pub taken: Vec<Taken>,
    pub limbs: Vec<Limb>,
    pub hands: Vec<Fingers>,
    pub chains: Vec<Chain>,
    /// What the end lacks, once that is known.
    pub closing: Option<Closing>,
    pub looping: bool,
    pub end: End,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct Length {
    pub seconds: f64,
    pub fps: f64,
    pub frames: usize,
}

impl<'a> Plan<'a> {
    pub fn new(ir: &'a ModelIr, spec: &'a Spec) -> Result<Self, Error> {
        let names = Names::new(&ir.bones, &spec.names)?;
        let base = Base::new(ir, spec.base.as_ref())?;
        let length = length(spec, &base)?;
        let tracks = tracks(spec, &names, length.seconds)?;
        let mut warnings: Vec<String> = base
            .travels()
            .into_iter()
            .chain(driven(&ir.bones, &tracks))
            .collect();
        let model = (ir, &base, length.seconds);
        let limbs = reach::all(spec, model, &names)?;
        Ok(Plan {
            chains: chain::all(spec, &names, &limbs, length.seconds)?,
            limbs,
            hands: shape::all(spec, (ir, length.seconds), &names, &mut warnings)?,
            warnings,
            closing: None,
            taken: Taken::all(spec, &names, length.seconds)?,
            bones: &ir.bones,
            base,
            length,
            tracks,
            looping: spec.looping,
            end: spec.end,
        })
    }
}

/// Tells about keys on bones that do not listen to them.
fn driven(bones: &[Bone], tracks: &[Track]) -> Vec<String> {
    let one = |(b, t): (&Bone, &Track)| {
        let keyed = !(t.moves.is_empty() && t.turns.is_empty());
        (keyed && b.procedural.is_some()).then(|| {
            let name = &b.name;
            format!(
                "{name:?} is moved by the engine itself, so its keys will not be seen in the game"
            )
        })
    };
    bones.iter().zip(tracks).filter_map(one).collect()
}

fn length(spec: &Spec, base: &Base<'_>) -> Result<Length, Error> {
    let own = match base {
        Base::Whole {
            last,
            fps,
            rate: Some(rate),
            ..
        } if *last > 0.0 => Some((last / rate, *fps)),
        _ => None,
    };
    let none = "is missing: only a base that is a whole sequence has a length of its own";
    let seconds = spec.seconds.or(own.map(|o| o.0));
    let seconds = seconds.ok_or_else(|| Error::spec("seconds", none))?;
    let fps = spec.fps.or(own.map(|o| o.1.clamp(1.0, MAX_FPS)));
    let fps = fps.unwrap_or(DEFAULT_FPS);
    let frames = (seconds * fps).round() + 1.0;
    if seconds > MAX_SECONDS || frames > MAX_FRAMES as f64 {
        let why = format!(
            "{seconds:.2} s at {fps} fps is {frames} frames. At most {MAX_SECONDS} s and \
             {MAX_FRAMES} frames are allowed: lower \"seconds\" or \"fps\""
        );
        return Err(Error::Limit(why));
    }
    Ok(Length {
        seconds,
        fps,
        frames: (frames as usize).max(2),
    })
}

/// Refuses a time after the end. Lengths are shown rounded, so one that
/// is over by a millisecond is the end.
pub fn inside(at: &str, t: f64, seconds: f64) -> Result<f64, Error> {
    if t > seconds + 1e-3 {
        let why = format!("{t} s is past the end ({seconds:.3} s)");
        return Err(Error::spec(at, why));
    }
    Ok(t.min(seconds))
}
