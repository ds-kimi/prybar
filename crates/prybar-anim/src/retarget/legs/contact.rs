use glam::DVec3;

/// A foot stands when it is no further from the height it stands at than
/// this, no faster, and gets no further, in lengths of the leg.
const LOW: f64 = 0.04;
const SLOW: f64 = 0.25;
const DRIFT: f64 = 0.15;
/// Seconds it must do so at least, and in which it goes over to it.
const SHORT: f64 = 0.1;
const BLEND: f64 = 0.15;

/// Holds a foot in one place while it stands. `flat` tells in which frames it
/// is turned as if it did: that of somebody who kneels is as low, but on its
/// toes. `ground` is how high the ankle is then, `long` the leg.
pub fn pin(path: &mut [DVec3], flat: &[bool], (ground, long): (f64, f64), fps: f64) {
    let mut held = Vec::new();
    for (from, till) in stands(path, flat, (ground, long), fps) {
        let sum: DVec3 = path[from..=till].iter().sum();
        let mut place = sum / (till - from + 1) as f64;
        place.z = ground;
        held.push((from, till, place));
    }
    let own = path.to_vec();
    for (i, p) in path.iter_mut().enumerate() {
        let next = held.iter().position(|h| h.1 >= i).unwrap_or(held.len());
        match held.get(next).filter(|h| h.0 <= i) {
            Some(h) => *p = h.2,
            None => {
                let near = [
                    next.checked_sub(1).map(|n| held[n]),
                    held.get(next).copied(),
                ];
                *p += toward(near, &own, i, BLEND * fps);
            }
        }
    }
}

/// How far a foot in the air is taken along by where it stood before and
/// where it will. `reach` is for how many frames.
fn toward(near: [Option<(usize, usize, DVec3)>; 2], own: &[DVec3], i: usize, reach: f64) -> DVec3 {
    let [before, after] = near;
    // Two of them never pull at once.
    let gap = before.zip(after).map(|(b, a)| (a.0 - b.1) as f64 / 2.0);
    let reach = gap.map_or(reach, |g| g.min(reach)).max(1.0);
    let edges = [before.map(|h| (h.1, h.2)), after.map(|h| (h.0, h.2))];
    let pull = |(edge, place): (usize, DVec3)| {
        let k = (1.0 - edge.abs_diff(i) as f64 / reach).max(0.0);
        (place - own[edge]) * (k * k * (3.0 - 2.0 * k))
    };
    edges.into_iter().flatten().map(pull).sum()
}

/// First and last frames of each time a foot stands.
fn stands(
    path: &[DVec3],
    flat: &[bool],
    (ground, long): (f64, f64),
    fps: f64,
) -> Vec<(usize, usize)> {
    let over = |a: DVec3, b: DVec3| (a - b).with_z(0.0).length();
    let still = |i: &usize| {
        let mut near = path[i.saturating_sub(1)..path.len().min(i + 2)].windows(2);
        let low = (path[*i].z - ground).abs() < LOW * long;
        flat[*i] && low && near.all(|w| over(w[1], w[0]) < SLOW * long / fps)
    };
    let mut out: Vec<(usize, usize)> = Vec::new();
    for i in (0..path.len()).filter(still) {
        match out.last_mut() {
            // One frame that jitters is no step.
            Some(last) if i - last.1 <= 2 => last.1 = i,
            _ => out.push((i, i)),
        }
    }
    // One that glides on slowly is meant to.
    let near = |s: &(usize, usize)| {
        let mut all = path[s.0..=s.1].iter();
        all.all(|p| over(*p, path[s.0]) < DRIFT * long)
    };
    out.retain(|s| (s.1 - s.0) as f64 >= SHORT * fps && near(s));
    out
}
