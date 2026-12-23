use prybar_mdl::ir::{IkChain, IkLock, ModelIr};

use crate::like::Bones;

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
}
