use glam::{DQuat, DVec3};

use crate::math::{arc, around, axis_angle, between, Rigid};

/// Degrees of twist from the usual pose, and of bend, that a wrist takes when
/// it has none of the other. Together they count as the sides of a square do.
const MOST: (f64, f64) = (90.0, 70.0);
/// How a hand sits on its forearm.
pub struct Wrist {
    /// To the hand, in the axes of the forearm.
    along: DVec3,
    /// To the fingers, in the axes of the hand.
    fingers: DVec3,
    /// A straight wrist as the model mostly has it.
    usual: DQuat,
}

impl Wrist {
    /// `on` with the bend taken off, so only the twist is left.
    fn straight(&self, on: &Rigid) -> DQuat {
        arc(on.rot * self.fingers, self.along) * on.rot
    }

    /// From the hand on its forearm in all poses there are.
    pub fn new(seen: &[Rigid], fingers: DVec3) -> Option<Self> {
        let along = seen.first()?.pos.try_normalize()?;
        let mut w = Wrist {
            along,
            fingers,
            usual: DQuat::IDENTITY,
        };
        w.usual = w.straight(&seen[0]);
        // Angles go round, so their middle is that of points on a circle.
        let (mut x, mut y) = (0.0, 0.0);
        for on in seen {
            let turn = around(w.straight(on) * w.usual.conjugate(), along);
            let (sin, cos) = libm::sincos(turn.to_radians());
            (x, y) = (x + cos, y + sin);
        }
        w.usual = axis_angle(along, libm::atan2(y, x).to_degrees()) * w.usual;
        Some(w)
    }

    /// The most seconds in a row past what a wrist can, and their first frame.
    pub fn longest(&self, path: &[Rigid], fps: f64) -> (f64, usize) {
        let (mut best, mut now) = ((0, 0), 0);
        for (f, on) in path.iter().enumerate() {
            let twist = around(self.straight(on) * self.usual.conjugate(), self.along);
            let bend = between(self.along, on.rot * self.fingers);
            let (twist, bend) = (twist / MOST.0, bend / MOST.1);
            let past = twist * twist + bend * bend > 1.0;
            now = if past { now + 1 } else { 0 };
            if now > best.0 {
                best = (now, f + 1 - now);
            }
        }
        (best.0 as f64 / fps, best.1)
    }
}
