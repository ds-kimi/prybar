mod find;
mod play;

pub use find::find;

use prybar_mdl::ir::{ModelIr, Pose};
use prybar_scene::pose;

use super::names::Names;
use super::stored::read;
use crate::math::Rigid;
use crate::retarget::{clip, Clip};
use crate::spec;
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
    /// A motion file on this model.
    Clip {
        clip: Clip,
        rate: Option<f64>,
    },
}

impl<'a> Base<'a> {
    pub fn new(
        ir: &'a ModelIr,
        base: Option<&spec::Base>,
        names: &Names<'_>,
    ) -> Result<Self, Error> {
        let Some(b) = base else {
            return Ok(Base::Still(bind(ir)));
        };
        let rate = |fps: f64| (!b.fit).then_some(fps * b.speed.unwrap_or(1.0));
        match b.bvh {
            None => Base::sequence(ir, b, rate),
            Some(_) => clip(ir, b, names).map(|clip| Base::Clip {
                rate: rate(clip.fps),
                clip,
            }),
        }
    }

    fn sequence(
        ir: &'a ModelIr,
        b: &spec::Base,
        rate: impl Fn(f64) -> Option<f64>,
    ) -> Result<Self, Error> {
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
            rate: rate(fps),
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
}

fn bind(ir: &ModelIr) -> Vec<Rigid> {
    let own = ir.bones.iter().map(|b| Pose {
        position: b.position,
        quat: b.quat,
    });
    own.map(Rigid::from).collect()
}
