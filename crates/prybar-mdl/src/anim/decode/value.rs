use crate::read::offset;
use crate::Result;
use prybar_io::Reader;

/// Rotation and position, three axes each.
const STREAMS: usize = 6;

/// Frame and bone being decoded plus where each run-length stream of each
/// bone stopped last time. Frames are decoded in order, so resuming from
/// the last run keeps a whole anim linear instead of rewalking every
/// stream from its start.
#[derive(Default)]
pub struct Step {
    pub frame: usize,
    pub bone: usize,
    /// `(run header offset, first frame of that run)` per bone and stream.
    runs: Vec<Option<(usize, usize)>>,
}

impl Step {
    /// Section changes restart frame numbering, so cursors are stale.
    pub fn reset(&mut self, bones: usize) {
        self.runs.clear();
        self.runs.resize(bones * STREAMS, None);
    }
}

/// Raw per-axis values of an `mstudioanim_valueptr_t` at one frame; a
/// zero offset means the axis does not move. `stream` is the slot of the
/// first axis among the bone's streams.
pub fn axis_values(r: &Reader, ptr: usize, stream: usize, step: &mut Step) -> Result<[f32; 3]> {
    let slot = step.bone * STREAMS + stream;
    let mut out = [0.0; 3];
    for (i, v) in out.iter_mut().enumerate() {
        let rel: i16 = r.read(ptr + i * 2)?;
        if rel != 0 {
            let start = offset(ptr, rel.into())?;
            let run = step.runs[slot + i].get_or_insert((start, 0));
            // Two sections may share their data, and the second starts over.
            if run.1 > step.frame {
                *run = (start, 0);
            }
            *v = f32::from(run_value(r, run, step.frame)?);
        }
    }
    Ok(out)
}

/// Walks the run-length stream: each run header is (valid, total), holding
/// `valid` stored values and repeating the last one up to `total` frames.
/// Every run covers at least one frame, so the walk is bounded by `frame`.
fn run_value(r: &Reader, run: &mut (usize, usize), frame: usize) -> Result<i16> {
    let (mut at, mut first) = *run;
    loop {
        let valid = usize::from(r.read::<u8>(at)?);
        let total = usize::from(r.read::<u8>(at + 1)?);
        if total == 0 {
            return Ok(0);
        }
        let k = frame - first;
        if k < total {
            *run = (at, first);
            let slot = if k < valid { k + 1 } else { valid };
            return Ok(r.read(at + slot * 2)?);
        }
        first += total;
        at += (valid + 1) * 2;
    }
}
