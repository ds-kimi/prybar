use std::collections::HashMap;

use prybar_mdl::ir::{SubModel, Vec3};

use super::shapes::Shapes;
use super::twins::Twins;

/// Units a shape may be off and still be the same.
pub const NEAR: f32 = 0.02;

/// What moves one vertex, in flex order.
type Moves = Vec<(i32, Vec3)>;

/// The vertices of `own` that each of `from`'s became. Lips and eyelids
/// have several in one place that part when the face moves, so of those
/// the ones that move most alike count.
pub fn pairs(own: (&SubModel, &Shapes), from: (&SubModel, &Shapes)) -> Vec<Vec<u32>> {
    let twins = Twins::new(&own.0.vertices);
    let (mine, theirs) = (by_vertex(own.1), by_vertex(from.1));
    let none = Moves::new();
    let mut out = Vec::with_capacity(from.0.vertices.len());
    for (i, v) in (0u32..).zip(&from.0.vertices) {
        let theirs = theirs.get(&i).unwrap_or(&none);
        let odd = |t: u32| {
            if own.1.is_empty() {
                // Exported without shape keys: only the normals are left
                // to tell them apart.
                let normal = own.0.vertices[t as usize].normal;
                let off = normal.iter().zip(v.normal).map(|(a, b)| (a - b).abs());
                return (off.sum::<f32>() * 10.0) as usize;
            }
            unlike(mine.get(&t).unwrap_or(&none), theirs)
        };
        let found: Vec<(usize, u32)> = twins.of(v).into_iter().map(|t| (odd(t), t)).collect();
        let least = found.iter().map(|f| f.0).min();
        let best = found.into_iter().filter(|f| Some(f.0) == least);
        out.push(best.map(|f| f.1).collect());
    }
    out
}

fn by_vertex(shapes: &Shapes) -> HashMap<u32, Moves> {
    let mut out: HashMap<u32, Moves> = HashMap::new();
    for (&(desc, vertex), &moved) in shapes {
        out.entry(vertex).or_default().push((desc, moved));
    }
    out.values_mut().for_each(|m| m.sort_by_key(|m| m.0));
    out
}

/// How many flexes move the two apart.
fn unlike(a: &Moves, b: &Moves) -> usize {
    let (mut a, mut b) = (a.iter().peekable(), b.iter().peekable());
    let mut out = 0;
    while let Some(desc) = [a.peek(), b.peek()]
        .into_iter()
        .flatten()
        .map(|m| m.0)
        .min()
    {
        let x = a.next_if(|m| m.0 == desc).map_or([0.0; 3], |m| m.1);
        let y = b.next_if(|m| m.0 == desc).map_or([0.0; 3], |m| m.1);
        out += usize::from(!near(&x, &y));
    }
    out
}

/// Whether two moves are one.
pub fn near(a: &Vec3, b: &Vec3) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < NEAR)
}
