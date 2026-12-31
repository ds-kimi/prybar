use prybar_mdl::ir::ModelIr;

use super::{Found, From};
use crate::bvh::Bvh;
use crate::retarget::Source;
use crate::rig::{name, Role};
use crate::Error;

/// Which joint went to which bone, and what is left on both sides.
pub fn told(f: &Found, ir: &ModelIr, bvh: &Bvh) -> Source {
    let bone = |i: usize| ir.bones[i].name.clone();
    let mut out = Source::default();
    for (i, from) in f.from.iter().enumerate() {
        match (from, f.named[i].0) {
            (Some(from), _) => {
                out.bones.insert(bone(i), joint(from, bvh));
            }
            (None, None | Some(Role::Finger | Role::Twist | Role::Tail)) => {}
            (None, Some(_)) => out.still.push(bone(i)),
        }
    }
    let used = |j: usize| f.from.iter().flatten().any(|f| f.a == j || f.b == j);
    let finger = |n: &str| name::read(n, false).0 == Some(Role::Finger);
    let joints = bvh.joints.iter().enumerate();
    let left = joints.filter(|(j, joint)| !used(*j) && !finger(&joint.name));
    out.unused = left.map(|(_, joint)| joint.name.clone()).collect();
    out
}

fn joint(f: &From, bvh: &Bvh) -> String {
    let name = |j: usize| bvh.joints[j].name.as_str();
    match f.k {
        0.0 => name(f.a).to_owned(),
        _ => format!("{} + {}", name(f.a), name(f.b)),
    }
}

impl Found {
    /// Refuses a file in which the joints a body needs were not found.
    pub fn whole(&self, ir: &ModelIr, bvh: &Bvh) -> Result<(), Error> {
        let legs = self.body.legs.iter().filter_map(|l| l.joints).flatten();
        let mut need = self.body.pelvis.into_iter().chain(legs);
        let Some(bone) = need.find(|&i| self.from[i].is_none()) else {
            return Ok(());
        };
        let names = bvh.joints.iter().take(40).map(|j| j.name.as_str());
        let names: Vec<&str> = names.collect();
        Err(Error::spec(
            "base.bvh",
            format!(
                "no joint is known to be {:?}: name it in \"map\", as {{\"joint\": \"bone\"}}. The \
                 joints are {}",
                ir.bones[bone].name,
                names.join(", ")
            ),
        ))
    }
}
