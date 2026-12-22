use glam::DVec4;

use super::between::{self, Between};
use crate::read::{Accessor, Doc, KeySampler};
use crate::Error;

/// Seconds a key may sit from a frame and still be on it: key times are
/// 32 bit, and a held key read a hair early gives the one before.
const ON_KEY: f64 = 1e-4;

/// One animated property of one node, read key by key from the buffer.
pub struct Track<'a> {
    times: Accessor<'a>,
    values: Accessor<'a>,
    between: Between,
    turns: bool,
}

impl<'a> Track<'a> {
    /// `turns` is whether it holds rotations. `None` without keys.
    pub fn open(doc: &'a Doc, s: &KeySampler, turns: bool) -> Result<Option<Self>, Error> {
        let kind = if turns { "VEC4" } else { "VEC3" };
        let track = Track {
            times: Accessor::open(doc, s.input, "SCALAR")?,
            values: Accessor::open(doc, s.output, kind)?,
            between: Between::named(s.interpolation.as_deref()),
            turns,
        };
        let need = track.times.count.checked_mul(track.between.per_key());
        if need.is_none_or(|n| n > track.values.count) {
            return Err(Error::invalid("a channel has fewer values than keys"));
        }
        Ok((track.times.count > 0).then_some(track))
    }

    /// The first and last key time.
    pub fn ends(&self) -> Option<(f64, f64)> {
        let at = |i: usize| Some(self.times.get(i)?[0]).filter(|t| t.is_finite());
        Some((at(0)?, at(self.times.count.checked_sub(1)?)?))
    }

    /// The value at `t` seconds, held before the first key and after the
    /// last. Rotations come out as a unit quaternion.
    pub fn at(&self, t: f64) -> Option<DVec4> {
        let (a, b) = self.around(t)?;
        let (from, to) = (self.times.get(a)?[0], self.times.get(b)?[0]);
        let held = to <= from || t <= from + ON_KEY;
        let k = if held { 0.0 } else { (t - from) / (to - from) };
        let value = |i: usize| self.values.get(i).map(|v| DVec4::from_slice(&v));
        let out = between::value(self.between, value, ((a, b), k, to - from), self.turns)?;
        let out = match self.turns {
            true => out.try_normalize()?,
            false => out,
        };
        out.is_finite().then_some(out)
    }

    /// The last key at or before `t` and the one after it. Keys out of
    /// order only give odd poses.
    fn around(&self, t: f64) -> Option<(usize, usize)> {
        let (mut low, mut high) = (0, self.times.count);
        while low < high {
            let middle = low + (high - low) / 2;
            match self.times.get(middle)?[0] <= t + ON_KEY {
                true => low = middle + 1,
                false => high = middle,
            }
        }
        Some((low.saturating_sub(1), low.min(self.times.count - 1)))
    }
}
