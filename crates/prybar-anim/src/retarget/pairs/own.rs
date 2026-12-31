use prybar_mdl::ir::ModelIr;
use prybar_scene::pose::parent;

use crate::retarget::body::{Body, Named, Tree};
use crate::rig::{self, Role};
use crate::Error;

const NO_BODY: &str = "the model has no pelvis and two legs that its bones tell of, so a BVH file \
                       cannot move it";

/// The body of a model.
pub struct Own {
    pub parents: Vec<Option<usize>>,
    /// What each bone is.
    pub named: Vec<Named>,
    pub body: Body,
}

impl Own {
    pub fn of(ir: &ModelIr) -> Result<Self, Error> {
        let bones = ir.bones.iter().enumerate();
        let parents: Vec<_> = bones.map(|(i, b)| parent(b, i)).collect();
        let named = rig::describe(ir, None).bones;
        let named = named.iter().map(|b| roll(&b.name, (b.role, b.side)));
        let named: Vec<Named> = named.collect();
        let body = Body::of(&Tree {
            names: &named,
            parents: &parents,
        });
        if body.pelvis.is_none() || body.legs.iter().any(|l| l.joints.is_none()) {
            return Err(Error::spec("base.bvh", NO_BODY));
        }
        Ok(Own {
            parents,
            named,
            body,
        })
    }
}

/// Whether a motion file can move the model, before there is one.
pub fn takes_motion(ir: &ModelIr) -> Result<(), Error> {
    if ir.bones.len() > crate::MAX_BONES {
        let (bones, most) = (ir.bones.len(), crate::MAX_BONES);
        let why = format!("the model has {bones} bones, at most {most} can be animated");
        return Err(Error::spec("base.bvh", why));
    }
    Own::of(ir).map(|_| ())
}

/// `LeftForeArmRoll` is no forearm: it is in the row of the limb, or beside
/// it, and only shares a turn.
pub fn roll(name: &str, own: Named) -> Named {
    match own.1.is_some() && name.to_ascii_lowercase().contains("roll") {
        true => (Some(Role::Twist), own.1),
        false => own,
    }
}
