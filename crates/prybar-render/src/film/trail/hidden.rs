use glam::Vec3;
use prybar_scene::mesh::Bounds;

use super::world;
use crate::film::clock::Clock;
use crate::film::Take;

/// Share of half the model's size a bone may stray between two cells
/// without a word.
const STRAYS: f32 = 0.12;

/// What a strip does not show: the bone that goes furthest off the straight
/// way between two cells next to each other, when that is far for a model of
/// this size. A wave whose swings fall on the cells looks like a still
/// hand.
pub fn hidden((take, clocks): (&Take, &[Clock]), cells: &[f32], size: &Bounds) -> Option<String> {
    let clock = clocks.last()?;
    let mut most = (size.radius() * STRAYS, None);
    for two in cells.windows(2) {
        let [from, till] = [two[0], two[1]].map(|t| clock.frame(t));
        let (a, b) = (places(take, from), places(take, till));
        for f in (from as usize + 1)..(till.ceil() as usize) {
            let k = (f as f32 - from) / (till - from);
            for (i, p) in places(take, f as f32).into_iter().enumerate() {
                let off = p.distance(a[i].lerp(b[i], k));
                if off > most.0 {
                    most = (off, Some((i, two[0], two[1])));
                }
            }
        }
    }
    let (off, Some((bone, from, till))) = most else {
        return None;
    };
    let name = &take.ir.bones.get(bone)?.name;
    Some(format!(
        "Between the cells at {from:.2} and {till:.2} s `{name}` goes {off:.1} units off the \
         straight way, which the strip does not show: look at a part of the time, or at more cells"
    ))
}

fn places(take: &Take, frame: f32) -> Vec<Vec3> {
    let all = world(take, frame);
    all.iter().map(|m| m.w_axis.truncate()).collect()
}
