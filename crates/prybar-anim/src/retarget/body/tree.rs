use super::{Limb, Named};
use crate::rig::{Role, Side};

pub struct Tree<'a> {
    pub names: &'a [Named],
    pub parents: &'a [Option<usize>],
}

impl Tree<'_> {
    /// Those above `i`, the nearest first, without the ones that only share
    /// a turn.
    pub fn above(&self, i: usize) -> Vec<usize> {
        let up = std::iter::successors(self.parents[i], |&p| self.parents[p]);
        up.filter(|&p| self.names[p].0 != Some(Role::Twist))
            .collect()
    }

    /// The first of that kind which hangs on no other one.
    pub fn top(&self, role: Role, side: Option<Side>) -> Option<usize> {
        let is =
            |i: usize| self.names[i].0 == Some(role) && (side.is_none() || self.names[i].1 == side);
        (0..self.names.len()).find(|&i| is(i) && !self.above(i).into_iter().any(is))
    }

    pub fn limb(&self, end: Role, side: Side) -> Limb {
        let Some(last) = self.top(end, Some(side)) else {
            return Limb::default();
        };
        let toe = |&i: &usize| {
            matches!(self.names[i].0, Some(Role::Toe | Role::Foot)) && self.parents[i] == Some(last)
        };
        let joints = match self.above(last)[..] {
            [lower, upper, ..] => Some([upper, lower, last]),
            _ => None,
        };
        Limb {
            before: joints.and_then(|j| self.above(j[0]).first().copied()),
            joints,
            toe: (0..self.names.len())
                .find(toe)
                .filter(|_| end == Role::Foot),
        }
    }

    /// What both limbs hang on. Afterwards `before` is only there when it is
    /// a bone of that limb alone.
    pub fn carrier(&self, limbs: &mut [Limb; 2]) -> Option<usize> {
        let [a, b] = [0, 1].map(|i| limbs[i].joints.map_or(Vec::new(), |j| self.above(j[0])));
        let both = a.iter().copied().find(|i| b.contains(i));
        for l in limbs {
            l.before = l
                .before
                .filter(|i| both.is_some() && !(a.contains(i) && b.contains(i)));
        }
        both
    }
}
