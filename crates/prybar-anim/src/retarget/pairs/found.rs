use prybar_mdl::ir::ModelIr;
use prybar_scene::pose::parent;

use super::{all, named::named, From};
use crate::bake::Names;
use crate::bvh::Bvh;
use crate::retarget::body::{Body, Limb, Named, Tree};
use crate::rig::{self, name, Role};
use crate::Error;

/// The body in a model and in a file, and what goes with what.
pub struct Found {
    pub parents: Vec<Option<usize>>,
    /// What each bone of the model is.
    pub named: Vec<Named>,
    pub from: Vec<Option<From>>,
    /// The parts of the model, and the joints that move those.
    pub body: Body,
    pub joints: Body,
}

const NO_BODY: &str = "the model has no pelvis and two legs that its bones tell of, so a BVH file \
                       cannot move it";

impl Found {
    pub fn new(
        ir: &ModelIr,
        bvh: &Bvh,
        names: &Names<'_>,
        map: &std::collections::BTreeMap<String, Option<String>>,
    ) -> Result<Self, Error> {
        let bones = ir.bones.iter().enumerate();
        let parents: Vec<_> = bones.map(|(i, b)| parent(b, i)).collect();
        let named_bones = rig::describe(ir, None).bones;
        let named_bones = named_bones.iter().map(|b| roll(&b.name, (b.role, b.side)));
        let named_bones: Vec<Named> = named_bones.collect();
        let body = Body::of(&Tree {
            names: &named_bones,
            parents: &parents,
        });
        if body.pelvis.is_none() || body.legs.iter().any(|l| l.joints.is_none()) {
            return Err(Error::spec("base.bvh", NO_BODY));
        }
        let mut from = all(parents.len(), &skeleton(bvh), &body);
        named(&mut from, bvh, map, |at, n| names.bone(at, n))?;
        let joints = moved(&body, &from);
        Ok(Found {
            parents,
            named: named_bones,
            from,
            body,
            joints,
        })
    }
}

fn skeleton(bvh: &Bvh) -> Body {
    // A wrist without a hand below it is the hand, so none counts as a leaf.
    let names = bvh
        .joints
        .iter()
        .map(|j| roll(&j.name, name::read(&j.name, false)));
    let parents: Vec<_> = bvh.joints.iter().map(|j| j.parent).collect();
    Body::of(&Tree {
        names: &names.collect::<Vec<_>>(),
        parents: &parents,
    })
}

/// The joints behind the parts of a body.
fn moved(body: &Body, from: &[Option<From>]) -> Body {
    let one = |i: usize| from[i].map(|f| f.main());
    let limb = |l: &Limb| Limb {
        before: l.before.and_then(one),
        joints: l
            .joints
            .and_then(|[a, b, c]| Some([one(a)?, one(b)?, one(c)?])),
        toe: l.toe.and_then(one),
    };
    let row = |r: &[usize]| r.iter().filter_map(|&i| one(i)).collect();
    Body {
        pelvis: body.pelvis.and_then(one),
        spine: row(&body.spine),
        neck: row(&body.neck),
        head: body.head.and_then(one),
        arms: [0, 1].map(|i| limb(&body.arms[i])),
        legs: [0, 1].map(|i| limb(&body.legs[i])),
    }
}

/// `LeftForeArmRoll` is no forearm: it is in the row of the limb, or beside
/// it, and only shares a turn.
fn roll(name: &str, own: Named) -> Named {
    match own.1.is_some() && name.to_ascii_lowercase().contains("roll") {
        true => (Some(Role::Twist), own.1),
        false => own,
    }
}
