//! What the parts of a skeleton are.

mod tree;

pub use tree::Tree;

use crate::rig::{Role, Side};

/// A bone or joint by its name: what it is and on which side.
pub type Named = (Option<Role>, Option<Side>);

/// Where the parts of a body are in a skeleton. Limbs are found from their
/// ends: `LeftLeg` is a thigh to some and a shin to others.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Body {
    pub pelvis: Option<usize>,
    /// Upward from the pelvis; the last carries the arms.
    pub spine: Vec<usize>,
    pub neck: Vec<usize>,
    pub head: Option<usize>,
    /// Left, right.
    pub arms: [Limb; 2],
    pub legs: [Limb; 2],
}

/// Clavicle or none, upper, lower, end, and the toe or none.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Limb {
    pub before: Option<usize>,
    pub joints: Option<[usize; 3]>,
    pub toe: Option<usize>,
}

impl Body {
    pub fn of(t: &Tree<'_>) -> Self {
        let sides = [Side::Left, Side::Right];
        let mut arms = sides.map(|s| t.limb(Role::Hand, s));
        let mut legs = sides.map(|s| t.limb(Role::Foot, s));
        let chest = t.carrier(&mut arms);
        let hips = t.carrier(&mut legs);
        legs.iter_mut().for_each(|l| l.before = None);
        let mut body = Body {
            pelvis: t.top(Role::Pelvis, None).or(hips),
            head: t.top(Role::Head, None),
            arms,
            legs,
            ..Body::default()
        };
        body.trunk(t, chest);
        body
    }

    /// The rows between pelvis and head. `chest` is what carries both arms.
    fn trunk(&mut self, t: &Tree<'_>, chest: Option<usize>) {
        let is = |i: usize, r: Role| t.names[i].0 == Some(r);
        let over = self.head.map_or(Vec::new(), |h| t.above(h));
        // Some skeletons hang the arms on the neck.
        let chest = chest.and_then(|c| {
            let mut up = std::iter::once(c).chain(t.above(c));
            up.find(|&i| !is(i, Role::Neck))
        });
        let chest = chest.or_else(|| over.iter().copied().find(|&i| is(i, Role::Spine)));
        let low = self
            .pelvis
            .map_or(Vec::new(), |p| [vec![p], t.above(p)].concat());
        self.spine = chest.map_or(Vec::new(), |c| [vec![c], t.above(c)].concat());
        self.neck = over.into_iter().take_while(|i| Some(*i) != chest).collect();
        for row in [&mut self.spine, &mut self.neck] {
            row.retain(|i| !low.contains(i));
            row.reverse();
        }
    }
}
