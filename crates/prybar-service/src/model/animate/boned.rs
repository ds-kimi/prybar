use super::SpecInput;
use crate::model::open;
use crate::{Result, ServiceError};
use prybar_anim::bones::{add, Added, BonesSpec};
use prybar_mdl::ModelIr;

/// The model `arg`, with the bones `spec` adds to it.
pub fn open_with(arg: &str, spec: Option<&SpecInput>) -> Result<(ModelIr, Option<Added>)> {
    let mut ir = open(arg)?;
    let put = |s: &SpecInput| {
        let made = BonesSpec::parse(&s.json()?).and_then(|b| add(&mut ir, &b));
        made.map_err(|e| ServiceError::invalid(s.label(), e))
    };
    let added = spec.map(put).transpose()?;
    Ok((ir, added))
}

/// How many bones were added.
pub fn count(added: &Option<Added>) -> usize {
    added.as_ref().map_or(0, |a| a.added.len())
}

/// Gives the last `added` bones the weight of the one above in every
/// sequence.
pub fn hang(all: &mut ModelIr, added: usize) {
    let first = all.bones.len() - added;
    for s in &mut all.sequences {
        for (i, b) in all.bones.iter().enumerate().skip(first) {
            let above = s.bone_weights.get(b.parent as usize).copied();
            if let Some((w, above)) = s.bone_weights.get_mut(i).zip(above) {
                *w = above;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    /// A file merged in gives bones it does not know no weight.
    #[test]
    fn new_bones_count_in_the_sequences_of_other_files() {
        let mut all = prybar_testkit::models::animated();
        for name in ["lid", "knob"] {
            let mut bone = all.bones[1].clone();
            (bone.name, bone.parent) = (name.into(), all.bones.len() as i32 - 1);
            all.bones.push(bone);
        }
        all.sequences[0].bone_weights = vec![1.0, 0.5, 0.0, 0.0];
        super::hang(&mut all, 2);
        assert_eq!(all.sequences[0].bone_weights, [1.0, 0.5, 0.5, 0.5]);
    }
}
