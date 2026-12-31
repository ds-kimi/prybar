use glam::DVec3;

use super::ease::eased;
use super::track::Ask;
use crate::spec::{Ease, End};
use crate::Spec;

#[derive(Debug, Clone)]
pub struct Point {
    pub t: f64,
    pub ease: Ease,
    pub ask: Ask,
    /// What of the bone gets to an `At`, in its own axes.
    pub point: DVec3,
    /// Places on the way to an `At`, in its axes.
    pub through: Vec<DVec3>,
}

/// Something at a time, and how it is reached from what is before it.
pub trait Timed {
    fn when(&self) -> (f64, Ease);
}

impl Timed for Point {
    fn when(&self) -> (f64, Ease) {
        (self.t, self.ease)
    }
}

/// Adds the ends nobody wrote: from the base pose, and back to it or to
/// the start when the spec says so.
pub fn close(list: &mut Vec<Point>, spec: &Spec, seconds: f64) {
    list.sort_by(|a, b| a.t.total_cmp(&b.t));
    let point = |t, ask| Point {
        t,
        ease: Ease::InOut,
        ask,
        point: DVec3::ZERO,
        through: Vec::new(),
    };
    let Some(first) = list.first() else { return };
    if first.t > 0.0 {
        list.insert(0, point(0.0, Ask::Nothing));
    }
    let open = list.last().is_some_and(|p| p.t < seconds);
    if open && spec.end == End::Base {
        list.push(point(seconds, Ask::Nothing));
    } else if open && spec.looping {
        list.push(Point {
            ease: Ease::InOut,
            t: seconds,
            through: Vec::new(),
            ..list[0].clone()
        });
    }
}

/// The keys around `t` and how far it is between them, eased.
pub fn between<T: Timed>(list: &[T], t: f64) -> Option<(&T, &T, f64)> {
    let next = list.partition_point(|p| p.when().0 <= t);
    let Some(b) = list.get(next) else {
        return list.last().map(|p| (p, p, 1.0));
    };
    let a = &list[next.checked_sub(1)?];
    let ((from, _), (to, ease)) = (a.when(), b.when());
    Some((a, b, eased(ease, (t - from) / (to - from))))
}
