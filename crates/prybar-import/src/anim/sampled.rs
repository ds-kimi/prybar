use prybar_mdl::ir::Pose;
use prybar_scene::pose::MAX_FRAMES;

use super::channels::Moves;
use super::Rig;
use crate::Error;

/// Every frame of `moves` at `fps`.
pub fn frames(
    rig: &mut Rig<'_>,
    moves: &Moves<'_>,
    fps: f32,
    room: &mut usize,
) -> Result<Vec<Vec<Pose>>, Error> {
    let fps = f64::from(fps);
    let (start, end) = moves.ends;
    let count = ((end - start).max(0.0) * fps).round() as usize;
    if count >= MAX_FRAMES {
        let why = format!("it is over {MAX_FRAMES} frames long at {fps} fps. Split it");
        return Err(Error::Limit(why));
    }
    let count = count + 1;
    let left = room.checked_sub(count.saturating_mul(rig.nodes.len()));
    *room = left.ok_or_else(|| {
        Error::Limit("the animations hold too much data. Import fewer at once".into())
    })?;
    let own = rig.channels(&moves.tracks);
    let at = |f: usize| rig.at(&own, start + f as f64 / fps);
    Ok((0..count).map(at).collect())
}
