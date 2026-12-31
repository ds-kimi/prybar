use glam::{DQuat, DVec3};

use super::ease::eased;
use super::names::Space;
use super::track::{Ask, Point, Track};
use crate::math::{axis_angle, slerp, Rigid};

/// Where one bone is without its keys, and the spaces they may be in.
pub struct Around<'a> {
    pub carried: Rigid,
    pub parent: Rigid,
    pub world: &'a [Rigid],
}

impl Around<'_> {
    fn space(&self, s: Option<Space>) -> Rigid {
        match s {
            None => self.carried,
            Some(Space::Model) => Rigid::IDENTITY,
            Some(Space::Parent) => self.parent,
            Some(Space::Bone(i)) => self.world[i],
        }
    }

    /// The bone with its keys, in the model.
    pub fn keyed(&self, track: &Track, t: f64) -> Rigid {
        let moved = between(&track.moves, t).map_or(DVec3::ZERO, |(a, b, k)| {
            let get = |ask: &Ask| match ask {
                Ask::Move(v, s) => self.space(*s).rot * *v,
                Ask::At(v, s) => {
                    let s = self.space(Some(*s));
                    s.pos + s.rot * *v - self.carried.pos
                }
                _ => DVec3::ZERO,
            };
            get(a).lerp(get(b), k)
        });
        let turned =
            between(&track.turns, t).map_or(DQuat::IDENTITY, |(a, b, k)| self.turn(a, b, k));
        Rigid {
            pos: self.carried.pos + moved,
            rot: (turned * self.carried.rot).normalize(),
        }
    }

    /// Two keys around the same axes go by degrees, so a wheel can turn
    /// more than once; others take the short way.
    fn turn(&self, a: &Ask, b: &Ask, k: f64) -> DQuat {
        let whole = |list: &[(DVec3, f64)], s: Option<Space>, k: f64| {
            let rot = self.space(s).rot;
            let each = list
                .iter()
                .map(|&(axis, deg)| axis_angle(rot * axis, deg * k));
            each.fold(DQuat::IDENTITY, |all, one| one * all)
        };
        match (a, b) {
            (Ask::Turn(a, s), Ask::Turn(b, r)) => {
                let pairs = || a.iter().zip(b);
                if s == r && a.len() == b.len() && pairs().all(|(a, b)| a.0 == b.0) {
                    let mix = pairs().map(|(a, b)| (a.0, a.1 + (b.1 - a.1) * k));
                    return whole(&mix.collect::<Vec<_>>(), *s, 1.0);
                }
                slerp(whole(a, *s, 1.0), whole(b, *r, 1.0), k)
            }
            (_, Ask::Turn(b, s)) => whole(b, *s, k),
            (Ask::Turn(a, s), _) => whole(a, *s, 1.0 - k),
            _ => DQuat::IDENTITY,
        }
    }
}

/// The keys around `t` and how far it is between them, eased.
fn between(list: &[Point], t: f64) -> Option<(&Ask, &Ask, f64)> {
    let next = list.partition_point(|p| p.t <= t);
    let Some(b) = list.get(next) else {
        return list.last().map(|p| (&p.ask, &p.ask, 1.0));
    };
    let a = &list[next.checked_sub(1)?];
    Some((&a.ask, &b.ask, eased(b.ease, (t - a.t) / (b.t - a.t))))
}
