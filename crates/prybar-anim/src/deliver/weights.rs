use prybar_mdl::ir::Bone;

use crate::bake::Names;
use crate::{Error, Spec};

/// One weight per bone when the spec gives any: its own, else that of the
/// nearest bone above it that has one, else none at all, so naming the
/// chest leaves hips and legs to what the body does anyway.
pub fn weights(bones: &[Bone], spec: &Spec) -> Result<Option<Vec<f32>>, Error> {
    if spec.weights.is_empty() {
        return Ok(None);
    }
    let names = Names::new(bones, &spec.names)?;
    let mut own = vec![None; bones.len()];
    for (name, w) in &spec.weights {
        let slot = &mut own[names.bone(&format!("weights.{name}"), name)?];
        if slot.replace(*w as f32).is_some() {
            let why = "is a bone that has a weight already, under another name";
            return Err(Error::spec(format!("weights.{name}"), why));
        }
    }
    Ok(Some((0..bones.len()).map(|i| of(bones, &own, i)).collect()))
}

fn of(bones: &[Bone], own: &[Option<f32>], bone: usize) -> f32 {
    let above = |&i: &usize| usize::try_from(bones[i].parent).ok().filter(|p| *p < i);
    std::iter::successors(Some(bone), above)
        .find_map(|i| own[i])
        .unwrap_or(0.0)
}
