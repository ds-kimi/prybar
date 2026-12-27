use prybar_mdl::ir::{Animation, IkChain, IkLock, IkRule, ModelIr};

use crate::like::Bones;

/// `STUDIO_IK_RELEASE`.
const RELEASE: i32 = 4;
/// Far more than a model has. A crafted one has so many that a rule for
/// each in every animation would fill the memory.
const MAX_RELEASED: usize = 256;

/// The new number of each IK chain of the other model; `None` for one
/// whose bone is gone.
pub struct Chains(Vec<Option<i32>>);

impl Chains {
    pub fn merge(ir: &mut ModelIr, like: &ModelIr, bones: &Bones) -> Self {
        let mut own = Vec::new();
        ir.ik_chains.clear();
        for chain in &like.ik_chains {
            own.push(bones.own(chain.bone).map(|bone| {
                ir.ik_chains.push(IkChain {
                    bone,
                    ..chain.clone()
                });
                ir.ik_chains.len() as i32 - 1
            }));
        }
        Chains(own)
    }

    pub fn locks(&self, locks: &[IkLock]) -> Vec<IkLock> {
        let one = |l: &IkLock| {
            let chain = usize::try_from(l.chain).ok()?;
            let chain = self.0.get(chain).copied().flatten()?;
            Some(IkLock { chain, ..l.clone() })
        };
        locks.iter().filter_map(one).collect()
    }

    /// The rules of an animation of the other model, if it has that one.
    pub fn rules(&self, theirs: Option<&Animation>, bones: &Bones) -> Vec<IkRule> {
        let Some(theirs) = theirs else {
            return self.released();
        };
        let one = |r: &IkRule| {
            let chain = self.0.get(usize::try_from(r.chain).ok()?);
            let chain = chain.copied().flatten()?;
            // A target of its own is a number the engine keeps, no chain.
            let slot = if r.slot == r.chain { chain } else { r.slot };
            Some(IkRule {
                chain,
                slot,
                bone: bones.own(r.bone).unwrap_or(-1),
                ..r.clone()
            })
        };
        theirs.ik_rules.iter().filter_map(one).collect()
    }

    /// The rules studiomdl gives an animation that has none: it lets go of
    /// every chain.
    pub fn released(&self) -> Vec<IkRule> {
        let one = |chain: i32| IkRule {
            kind: RELEASE,
            chain,
            slot: chain,
            bone: -1,
            influence: [0.0, 0.0, 1.0, 1.0],
            ..IkRule::default()
        };
        let own = self.0.iter().flatten();
        own.take(MAX_RELEASED).map(|&c| one(c)).collect()
    }
}
