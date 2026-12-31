use prybar_mdl::ir::ModelIr;

use super::legs::Track;
use super::pairs::{told, Found};
use super::place::place;
use super::turns::{facing, turned};
use super::work::Work;
use super::Source;
use crate::bake::{under_parents, Names};
use crate::bvh::Bvh;
use crate::math::Rigid;
use crate::spec::Base;
use crate::{Error, MAX_FPS, MAX_SECONDS};

/// A stretch of a file as poses of the model.
pub struct Clip {
    /// Every bone relative to its parent.
    pub frames: Vec<Vec<Rigid>>,
    pub fps: f64,
    pub source: Source,
}

pub fn clip(ir: &ModelIr, base: &Base, names: &Names<'_>) -> Result<Clip, Error> {
    let Some(bvh) = base.clip.as_deref() else {
        return Err(Error::spec("base.bvh", "the file was not read"));
    };
    let found = Found::new(ir, bvh, names, &base.map)?;
    found.whole(ir, bvh)?;
    let mut source = told(&found, ir, bvh);
    let w = Work::new(ir, bvh, found)?;
    let (poses, fps) = stretch(bvh, base)?;
    let spin = facing(&w, &poses[0]);
    let mut track = Track::new(&w, &poses, spin, fps);
    source.travel = short(track.travel.length());
    if base.in_place {
        track.stay();
    }
    let one = |(f, pose): (usize, &Vec<Rigid>)| {
        let world = place(&w, turned(&w, pose, spin), &track, f);
        under_parents(&ir.bones, &world)
    };
    Ok(Clip {
        frames: poses.iter().enumerate().map(one).collect(),
        fps,
        source,
    })
}

impl Clip {
    /// The same, with how fast the body goes when a second of the animation
    /// plays `rate` frames.
    pub fn told(self, rate: f64) -> Source {
        let long = (self.frames.len() - 1).max(1) as f64 / rate;
        Source {
            speed: short(self.source.travel / long),
            ..self.source
        }
    }
}

fn short(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// The joints from `from` till `till`, and how many of those a second has: no
/// more than can be written.
fn stretch(bvh: &Bvh, base: &Base) -> Result<(Vec<Vec<Rigid>>, f64), Error> {
    let end = (bvh.frames() - 1) as f64 * bvh.step;
    let (from, till) = (base.from.unwrap_or(0.0), base.till.unwrap_or(end));
    let late = |at: &str, t: f64| {
        let why = format!("{t} s is past the end of the file ({end:.3} s)");
        Err(Error::spec(at, why))
    };
    if from > end + 1e-3 {
        return late("base.from", from);
    }
    if till > end + 1e-3 {
        return late("base.till", till);
    }
    if till - from > MAX_SECONDS + 1e-3 {
        let why = format!(
            "The file has {end:.1} s, at most {MAX_SECONDS} s can be used: give base.from and \
             base.till"
        );
        return Err(Error::Limit(why));
    }
    let frame = |t: f64| ((t / bvh.step).round() as usize).min(bvh.frames() - 1);
    let every = ((1.0 / bvh.step / MAX_FPS - 0.01).ceil() as usize).max(1);
    let all = (frame(from)..=frame(till)).step_by(every);
    Ok((
        all.map(|f| bvh.pose(f)).collect(),
        1.0 / bvh.step / every as f64,
    ))
}
