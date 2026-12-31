use super::{read, Base};
use crate::math::Rigid;
use crate::Source;

/// Motion capture often has 120 frames a second, more than a game needs.
const PLENTY: f64 = 30.0;

impl Base<'_> {
    /// What became of the skeleton of a motion file, played in `seconds`.
    pub fn source(self, seconds: f64) -> Option<Source> {
        let Base::Clip { clip, rate } = self else {
            return None;
        };
        let whole = (clip.frames.len() - 1) as f64 / seconds;
        Some(clip.told(rate.unwrap_or(whole).max(1e-6)))
    }

    /// The seconds and the frames per second it gives the animation, when it
    /// has a length of its own.
    pub fn own(&self) -> Option<(f64, f64)> {
        let (last, fps, rate) = match self {
            Base::Still(_) => return None,
            Base::Whole {
                last, fps, rate, ..
            } => (*last, *fps, (*rate)?),
            Base::Clip { clip, rate } => {
                let last = clip.frames.len() - 1;
                (last as f64, clip.fps.min(PLENTY), (*rate)?)
            }
        };
        (last > 0.0).then_some((last / rate, fps))
    }

    /// Every bone relative to its parent at `t` of `seconds`.
    pub fn at(&self, t: f64, seconds: f64) -> Vec<Rigid> {
        match self {
            Base::Still(pose) => pose.clone(),
            Base::Whole {
                ir,
                seq,
                last,
                rate,
                loops,
                ..
            } => {
                let frame = rate.map_or(t / seconds * last, |r| t * r);
                // A hair past the end is the end, not the start again.
                let again = *loops && *last > 0.0 && frame > last + 1e-3;
                read(ir, *seq, if again { frame % last } else { frame })
            }
            Base::Clip { clip, rate } => {
                let last = (clip.frames.len() - 1) as f64;
                let frame = rate.map_or(t / seconds * last, |r| t * r).clamp(0.0, last);
                let (from, to) = (&clip.frames[frame as usize], frame.ceil() as usize);
                let pairs = from.iter().zip(&clip.frames[to]);
                pairs.map(|(a, b)| a.toward(*b, frame.fract())).collect()
            }
        }
    }
}
