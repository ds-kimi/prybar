use glam::{DQuat, DVec3};
use prybar_mdl::ir::ModelIr;

use super::body::Body;
use super::legs::{rides, Ride};
use super::pairs::{Found, From};
use super::rest::Rest;
use super::size::{hips, legs};
use super::turns::aligned;
use crate::bvh::Bvh;
use crate::rig::{bones::place, under};
use crate::Error;

/// Both skeletons and what goes with what: all but the motion.
pub struct Work {
    pub parents: Vec<Option<usize>>,
    pub from: Vec<Option<From>>,
    /// The parts of the model, and the joints that move those.
    pub body: Body,
    pub joints: Body,
    pub ours: Rest,
    pub theirs: Rest,
    /// From the axes of the file to those of the model.
    pub to: DQuat,
    /// How long the legs are, and how much longer than in the file.
    pub long: f64,
    pub ratio: f64,
    /// How high the ankle is when the foot stands.
    pub ankle: f64,
    /// The middle between the hips, seen from the pelvis.
    pub hips: DVec3,
    /// The pelvis and all above it.
    pub fixed: Vec<bool>,
    pub align: Vec<DQuat>,
    pub rides: Vec<Ride>,
}

const LYING: &str = "in its bind pose the model does not stand upright, so there is nothing to \
                     compare the file with";
const NO_REST: &str =
    "with no joint turned the skeleton of the file does not stand upright. Export \
                       it with a T-pose as its rest (Kimodo: --bvh_standard_tpose)";

impl Work {
    pub fn new(ir: &ModelIr, bvh: &Bvh, found: Found) -> Result<Self, Error> {
        let fail = |why: &str| Error::spec("base.bvh", why);
        let (body, joints, parents) = (found.body, found.joints, found.parents);
        let ours = Rest::new(place(ir, &[]), &body).ok_or_else(|| fail(LYING))?;
        let theirs = Rest::of(bvh, &joints).ok_or_else(|| fail(NO_REST))?;
        let pelvis = body.pelvis.unwrap_or_default();
        let on = ours.pose[pelvis];
        let (long, ankle) = legs(&ours.pose, &body);
        let mut w = Work {
            to: (ours.axes() * theirs.axes().conjugate()).normalize(),
            long,
            ankle,
            ratio: long / legs(&theirs.pose, &joints).0,
            hips: on.rot.conjugate() * (hips(&ours.pose, &body) - on.pos),
            fixed: (0..parents.len())
                .map(|i| i == pelvis || under(pelvis, i, &parents))
                .collect(),
            align: Vec::new(),
            rides: rides(&body, &ours, &found.named, &parents),
            from: found.from,
            parents,
            body,
            joints,
            ours,
            theirs,
        };
        w.align = aligned(&w);
        Ok(w)
    }
}
