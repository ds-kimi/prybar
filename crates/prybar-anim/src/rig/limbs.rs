use prybar_mdl::ir::ModelIr;
use serde::Serialize;

use super::palm::{palm, Palm};
use super::{under, BoneInfo, Role, Side};

/// Two bones that bend at a joint and what is at their end.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Limb {
    pub name: String,
    /// Upper, lower, end.
    pub bones: [String; 3],
    /// Bones that share its turn.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub twist: Vec<String>,
    /// How far the end can be from where the limb starts.
    pub reach: f64,
    /// Where the fingers and the palm of a hand point, in its own axes: what
    /// to give `face` of a reach.
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub palm: Option<Palm>,
}

pub fn all(ir: &ModelIr, bones: &[BoneInfo], parents: &[Option<usize>]) -> Vec<Limb> {
    let named = bones.iter().enumerate();
    let named = named.filter_map(|(i, b)| Some((title(b)?, i)));
    // The model's own IK chains, for limbs no name gave away.
    let own = ir.ik_chains.iter().filter_map(|c| {
        let end = usize::try_from(c.bone).ok().filter(|&i| i < bones.len())?;
        Some((c.name.clone(), end))
    });
    let mut out: Vec<Limb> = Vec::new();
    for (name, end) in named.chain(own) {
        let Some(mut limb) = limb(name, end, bones, parents) else {
            continue;
        };
        if out.iter().any(|l| l.bones[2] == limb.bones[2]) {
            continue;
        }
        let same = out.iter().filter(|l| l.name.starts_with(&limb.name));
        let count = same.count();
        if count > 0 {
            limb.name = format!("{}_{}", limb.name, count + 1);
        }
        out.push(limb);
    }
    out
}

/// `left_hand` and the like; `None` for what ends no limb.
fn title(b: &BoneInfo) -> Option<String> {
    let what = match b.role? {
        Role::Hand => "hand",
        Role::Foot => "foot",
        _ => return None,
    };
    Some(match b.side {
        Some(Side::Left) => format!("left_{what}"),
        Some(Side::Right) => format!("right_{what}"),
        None => what.into(),
    })
}

fn limb(name: String, end: usize, bones: &[BoneInfo], parents: &[Option<usize>]) -> Option<Limb> {
    let twist = |i: usize| bones[i].role == Some(Role::Twist);
    let above = |i: usize| std::iter::successors(parents[i], |&p| parents[p]).find(|&p| !twist(p));
    let lower = above(end)?;
    let upper = above(lower)?;
    let at = |i: usize| glam::DVec3::from_array(bones[i].at);
    let reach = at(upper).distance(at(lower)) + at(lower).distance(at(end));
    let turns = (0..bones.len()).filter(|&i| twist(i) && under(i, upper, parents));
    Some(Limb {
        name,
        bones: [upper, lower, end].map(|i| bones[i].name.clone()),
        twist: turns.map(|i| bones[i].name.clone()).collect(),
        reach: (reach * 1e3).round() / 1e3,
        palm: palm(bones, end, parents),
    })
}
