// limits: allow fns -- keys in their spaces, one small step each
use glam::{DQuat, DVec3};

use super::point::{between, Point};
use super::track::{Ask, Track};
use crate::bake::names::Space;
use crate::math::{along, axis_angle, slerp, Rigid};

/// Where one bone is without its keys, and the spaces they may be in.
pub struct Around<'a> {
    carried: Rigid,
    parent: Rigid,
    world: &'a [Rigid],
}

impl<'a> Around<'a> {
    pub fn new(carried: Rigid, parent: Rigid, world: &'a [Rigid]) -> Self {
        Around {
            carried,
            parent,
            world,
        }
    }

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
        let rot = self.turned(track, t);
        let moved = between(&track.moves, t);
        let moved = moved.map_or(DVec3::ZERO, |(a, b, k)| {
            // The way of a point starts where the bone was turned then.
            let was = if b.through.is_empty() {
                rot
            } else {
                self.turned(track, a.t)
            };
            self.moved((a, was), (b, rot), k)
        });
        Rigid {
            pos: self.carried.pos + moved,
            rot,
        }
    }

    fn turned(&self, track: &Track, t: f64) -> DQuat {
        let turned = between(&track.turns, t);
        let turned = turned.map_or(DQuat::IDENTITY, |(a, b, k)| self.turn(&a.ask, &b.ask, k));
        (turned * self.carried.rot).normalize()
    }

    /// How far the bone is moved between two keys, turned as given at each.
    fn moved(&self, (a, was): (&Point, DQuat), (b, rot): (&Point, DQuat), k: f64) -> DVec3 {
        let get = |p: &Point, rot: DQuat| match &p.ask {
            Ask::Move(v, s) => self.space(*s).rot * *v,
            Ask::At(v, s) => {
                let s = self.space(Some(*s));
                s.pos + s.rot * *v - rot * p.point - self.carried.pos
            }
            _ => DVec3::ZERO,
        };
        let (from, to) = (get(a, was), get(b, rot));
        let space = match b.ask {
            Ask::At(_, space) if !b.through.is_empty() => self.space(Some(space)),
            _ => return from.lerp(to, k),
        };
        let tip = |rot: DQuat| self.carried.pos + rot * b.point;
        let mut way = vec![from + tip(was)];
        way.extend(b.through.iter().map(|&v| space.pos + space.rot * v));
        way.push(to + tip(rot));
        along(&way, k) - tip(rot)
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
