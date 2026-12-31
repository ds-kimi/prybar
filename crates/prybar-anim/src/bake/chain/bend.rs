use glam::DVec3;

use super::step::{share, Acts};

/// The least distance between the ends of two bones in a row, over their
/// length: they bend by about 120 degrees at most.
const OPEN: f64 = 0.5;

/// Keeps bones from folding back on the one before. A rope held in its middle
/// would, and then nothing says to which side the rest of it is turned: it
/// flips over from one frame to the next. Those that are bent more by
/// themselves stay so.
pub fn bends(at: &mut [DVec3], acts: &Acts<'_>) {
    let pinned = |i: usize| acts.pins.iter().any(|p| p.0 == i);
    for (i, long) in acts.long.windows(2).enumerate() {
        let own = acts.own[i].distance(acts.own[i + 2]);
        let least = ((long[0] + long[1]) * OPEN).min(own);
        let line = at[i + 2] - at[i];
        let far = line.length();
        if far < least {
            let off = line.normalize_or(DVec3::X) * (least - far);
            // The end of the last bone holds nothing, so it gives way alone.
            let tip = i + 3 == at.len();
            let (a, b) = share(tip || pinned(i), pinned(i + 2));
            at[i] -= off * a;
            at[i + 2] += off * b;
        }
    }
}
