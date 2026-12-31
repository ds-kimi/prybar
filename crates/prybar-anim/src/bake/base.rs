use prybar_mdl::ir::{Animation, ModelIr, Pose};
use prybar_scene::pose;

use crate::math::Rigid;
use crate::spec::{self, hint};
use crate::Error;

/// The pose under everything, over time.
pub enum Base<'a> {
    Still(Vec<Rigid>),
    Whole {
        ir: &'a ModelIr,
        seq: usize,
        /// The last stored frame.
        last: f64,
        /// Its own frames per second.
        fps: f64,
        /// Stored frames per second of the new animation; `None` when it
        /// takes up all of it.
        rate: Option<f64>,
        loops: bool,
    },
}

impl<'a> Base<'a> {
    pub fn new(ir: &'a ModelIr, base: Option<&spec::Base>) -> Result<Self, Error> {
        let Some(b) = base else {
            let bind = ir.bones.iter().map(|b| Pose {
                position: b.position,
                quat: b.quat,
            });
            return Ok(Base::Still(bind.map(Rigid::from).collect()));
        };
        let (seq, anim) = find(ir, &b.sequence)?;
        let last = (anim.frames.len().min(pose::MAX_FRAMES) - 1) as f64;
        if let Some(f) = b.frame {
            if f > last {
                let why = format!("{:?} ends at frame {last}", b.sequence);
                return Err(Error::spec("base.frame", why));
            }
            return Ok(Base::Still(read(ir, seq, f)));
        }
        let fps = f64::from(pose::rate(anim));
        Ok(Base::Whole {
            ir,
            seq,
            last,
            fps,
            rate: (!b.fit).then_some(fps * b.speed.unwrap_or(1.0)),
            loops: ir.sequences[seq].flags & 1 != 0,
        })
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
        }
    }
}

/// A sequence that can stand on its own, and what it plays.
fn find<'a>(ir: &'a ModelIr, name: &str) -> Result<(usize, &'a Animation), Error> {
    let fail = |why: String| Error::spec("base.sequence", why);
    let names = || ir.sequences.iter().map(|s| s.name.as_str());
    let seq = names().position(|n| n.eq_ignore_ascii_case(name));
    let missing = || format!("the model has no sequence {name:?}.{}", hint(name, names()));
    let seq = seq.ok_or_else(|| fail(missing()))?;
    if pose::layer(ir, seq).is_some() {
        let why = "is a layer the game adds onto another pose, not a pose of its own";
        return Err(fail(format!("{name:?} {why}")));
    }
    let anim = pose::animation(ir, seq).filter(|a| !a.frames.is_empty());
    let empty = || {
        fail(format!(
            "{name:?} has no frames here: its .ani file is missing"
        ))
    };
    Ok((seq, anim.ok_or_else(empty)?))
}

/// Every bone at a fractional `frame`, one of the stored ones when it is
/// that but for the rounding of the time it came from. Blended here and
/// not by `pose::sample`, whose sine is not the same on every system.
fn read(ir: &ModelIr, seq: usize, frame: f64) -> Vec<Rigid> {
    let near = frame.round();
    let frame = if (frame - near).abs() < 1e-3 {
        near
    } else {
        frame
    };
    let stored = |i: f64| {
        let anim = pose::animation(ir, seq);
        let poses = anim.and_then(|a| pose::frame(&ir.bones, a, i as usize, false));
        poses.unwrap_or_default().into_iter().map(Rigid::from)
    };
    let last = pose::animation(ir, seq).map_or(0, |a| a.frames.len().saturating_sub(1));
    let from = frame.clamp(0.0, last as f64).floor();
    let to = (from + 1.0).min(last as f64);
    let k = (frame - from).clamp(0.0, 1.0);
    let pairs = stored(from).zip(stored(to));
    pairs
        .map(|(a, b)| if k == 0.0 { a } else { a.toward(b, k) })
        .collect()
}
