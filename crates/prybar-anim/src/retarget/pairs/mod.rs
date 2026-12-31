//! Which joint of a file moves which bone of a model.

mod found;
mod named;
mod own;
mod told;

pub use found::Found;
pub use own::takes_motion;
pub use told::told;

use super::body::{Body, Limb};

/// What moves a bone: a joint, or something between two.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct From {
    pub a: usize,
    pub b: usize,
    pub k: f64,
}

impl From {
    pub fn one(a: usize) -> Self {
        From { a, b: a, k: 0.0 }
    }

    /// The nearer of the two.
    pub fn main(&self) -> usize {
        if self.k > 0.5 {
            self.b
        } else {
            self.a
        }
    }
}

/// For each of `count` bones what moves it, from the parts of both bodies.
pub fn all(count: usize, joints: &Body, bones: &Body) -> Vec<Option<From>> {
    let mut out = vec![None; count];
    let mut put = |bone: Option<usize>, joint: Option<usize>| {
        if let Some((b, j)) = bone.zip(joint) {
            out[b] = Some(From::one(j));
        }
    };
    put(bones.pelvis, joints.pelvis);
    put(bones.head, joints.head);
    let limbs = |b: &Body| -> Vec<Limb> { b.arms.iter().chain(&b.legs).cloned().collect() };
    for (b, j) in limbs(bones).iter().zip(limbs(joints)) {
        put(b.before, j.before);
        put(b.toe, j.toe);
        for n in 0..3 {
            put(b.joints.map(|x| x[n]), j.joints.map(|x| x[n]));
        }
    }
    let low: Vec<usize> = joints
        .pelvis
        .into_iter()
        .chain(joints.spine.clone())
        .collect();
    let high = low.last().into_iter().chain(&joints.neck).copied();
    let high: Vec<usize> = high.chain(joints.head).collect();
    row(&mut out, (&bones.spine, 0), &low);
    // The head is a place of its own, past the last bone of the neck.
    row(&mut out, (&bones.neck, 1), &high);
    out
}

/// Spreads a row of joints over a row of bones, which may be more or fewer.
fn row(out: &mut [Option<From>], (bones, more): (&[usize], usize), joints: &[usize]) {
    let Some(last) = joints.len().checked_sub(1) else {
        return;
    };
    for (n, &b) in bones.iter().enumerate() {
        let at = ((n + 1) * last) as f64 / (bones.len() + more) as f64;
        let a = at as usize;
        let (k, next) = (at - a as f64, (a + 1).min(last));
        out[b] = Some(match k < 1e-9 {
            true => From::one(joints[a]),
            false => From {
                a: joints[a],
                b: joints[next],
                k,
            },
        });
    }
}
