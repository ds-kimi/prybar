use prybar_mdl::ir::{Animation, ModelIr, Pose};
use prybar_scene::pose;

use super::stored::read;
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
        let (seq, anim) = find(ir, "base.sequence", &b.sequence)?;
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

    /// Tells when the base also moves the whole model, which frames do not
    /// hold.
    pub fn travels(&self) -> Option<String> {
        let Base::Whole { ir, seq, .. } = self else {
            return None;
        };
        let moves = pose::animation(ir, *seq).is_some_and(|a| !a.movements.is_empty());
        let name = &ir.sequences[*seq].name;
        moves.then(|| {
            format!("{name:?} moves the whole model along (walkframe); the new one stays in place")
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
pub fn find<'a>(ir: &'a ModelIr, at: &str, name: &str) -> Result<(usize, &'a Animation), Error> {
    let fail = |why: String| Error::spec(at, why);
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
