mod loose;

pub(crate) use loose::{carriers, loose, Loose};

use std::sync::OnceLock;

use prybar_mdl::ir::ModelIr;
use prybar_scene::pose::parent;

use crate::math::Rigid;
use crate::rig::poses::Shown;
use crate::rig::{describe, Rig, Role};

/// A model with what its own sequences tell of it: what clips are read and
/// checked against. Made once, for any number of clips.
pub struct Known<'a> {
    pub ir: &'a ModelIr,
    pub rig: Rig,
    pub(crate) parents: Vec<Option<usize>>,
    pub(crate) shown: Shown,
    /// For each sequence and limb, the seconds it holds a wrist wrung. Only
    /// made when a clip asks for it.
    pub(crate) wrung: OnceLock<Vec<Vec<f64>>>,
}

impl<'a> Known<'a> {
    pub fn new(ir: &'a ModelIr) -> Self {
        Self {
            rig: describe(ir, None),
            parents: (ir.bones.iter().enumerate())
                .map(|(i, b)| parent(b, i))
                .collect(),
            shown: Shown::new(ir),
            wrung: OnceLock::new(),
            ir,
        }
    }

    pub(crate) fn bone(&self, name: &str) -> Option<usize> {
        self.rig.bones.iter().position(|b| b.name == name)
    }

    pub(crate) fn with_role(&self, role: Role) -> Vec<usize> {
        let all = self.rig.bones.iter().enumerate();
        all.filter(|b| b.1.role == Some(role))
            .map(|b| b.0)
            .collect()
    }

    /// Bone `i` seen from `on` in the model's own poses, but for those of
    /// the sequence `but`, so that one can be checked against the others.
    pub(crate) fn own(&self, (i, on): (usize, Option<usize>), but: Option<usize>) -> Vec<Rigid> {
        let seen = self.shown.seen(i, on).into_iter().zip(&self.shown.of);
        seen.filter(|s| Some(*s.1) != but).map(|s| s.0).collect()
    }
}
