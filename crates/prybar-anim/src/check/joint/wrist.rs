use crate::check::{found, Check, Finding};
use crate::math::{arc, around, axis_angle, between, Rigid};
use crate::rig::Limb;
use crate::{Clip, Known};
use glam::{DQuat, DVec3};

/// Degrees of twist from the usual pose, and of bend, that a wrist takes when
/// it has none of the other. Together they count as the sides of a square do.
const MOST: (f64, f64) = (90.0, 70.0);
/// Seconds it may be past that, and how much longer than in the sequences of
/// the model: a hand passes through odd poses, it does not work in them.
const LONG: (f64, f64) = (0.4, 1.5);

/// How a hand sits on its forearm.
struct Wrist {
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
    fn new(seen: &[Rigid], fingers: DVec3) -> Option<Self> {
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
    fn longest(&self, path: &[Rigid], fps: f64) -> (f64, usize) {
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

/// A hand that works with its wrist wrung. Turn and bend of it may each be
/// fine: it is both at once, and for how long.
pub fn wrist(k: &Known, clip: &Clip, own: Option<usize>) -> Vec<Finding> {
    let one = |l: &Limb| {
        let palm = l.palm.as_ref()?;
        let (arm, hand) = (k.bone(&l.bones[1])?, k.bone(&l.bones[2])?);
        let seen = k.own((hand, Some(arm)), own);
        let w = Wrist::new(&seen, DVec3::from_array(palm.fingers).normalize_or_zero())?;
        let (long, from) = w.longest(&clip.seen(hand, Some(arm)), clip.fps);
        let as_long = |s: usize| {
            let other = Clip::of(k.ir, s).filter(|_| Some(s) != own);
            other.is_some_and(|c| w.longest(&c.seen(hand, Some(arm)), c.fps).0 * LONG.1 >= long)
        };
        if long < LONG.0 || (0..k.ir.sequences.len()).any(as_long) {
            return None;
        }
        let hint = "is twisted and bent at once for this long, more than a wrist can: let the forearm come from where the fingers point away from, with the elbow (\"roll\" of the reach) or the shoulder";
        let what = (Check::BentWrist, (hand, from));
        Some(found((k, clip), what.0, what.1, (long, "seconds"), hint))
    };
    k.rig.limbs.iter().filter_map(one).collect()
}
