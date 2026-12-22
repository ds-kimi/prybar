use glam::DMat4;

use super::agree::{choose, near};
use super::joints::used;
use super::Binds;
use crate::limits::MAX_SKINS;
use crate::read::{Accessor, Doc, Skin};
use crate::report::ImportReport;
use crate::space::rigid;
use crate::tree::Tree;
use crate::Error;

const POSED: &str = "are not in their bind pose in the file; the bind pose is used";

/// Mesh space to Source space for each skin; those no shown mesh uses
/// are not read.
pub fn all(
    doc: &Doc,
    tree: &Tree,
    space: &DMat4,
    binds: &mut Binds,
    report: &mut ImportReport,
) -> Result<Vec<DMat4>, Error> {
    let used = used(doc, tree);
    if used.len() > MAX_SKINS {
        let why = format!("The meshes use over {MAX_SKINS} skins; join them first");
        return Err(Error::Limit(why));
    }
    let one = |(i, s): (usize, &Skin)| match used.contains(&i) {
        true => skin(doc, tree, (s, space), binds, report),
        false => Ok(*space),
    };
    doc.gltf.skins.iter().enumerate().map(one).collect()
}

/// Mesh space to Source space for `skin`, and the bind pose of each of
/// its joints (joint to Source) added to `binds`; the first skin to name
/// a joint decides. The bind pose comes from the inverse bind matrices:
/// the nodes may hold any frame of an animation.
fn skin(
    doc: &Doc,
    tree: &Tree,
    (skin, space): (&Skin, &DMat4),
    binds: &mut Binds,
    report: &mut ImportReport,
) -> Result<DMat4, Error> {
    let posed = skin.joints.iter().map(|&j| *space * tree.world[j]);
    let posed: Vec<DMat4> = posed.collect();
    let Some(inverse) = skin.inverse_bind_matrices else {
        return Ok(binds.unbound(skin, &posed, report).unwrap_or(*space));
    };
    let binding = binding(doc, inverse, posed.len())?;
    let place = choose([*space * above(tree, skin), *space], &binding, &posed);
    let mut off = 0;
    for ((&j, bind), now) in skin.joints.iter().zip(&binding).zip(&posed) {
        let bound = bind.map_or(*now, |b| place * b);
        let moved = !near(&bound, now);
        off += usize::from(moved);
        binds.add(j, bound, moved.then(|| bound * now.inverse()));
    }
    if off > 0 {
        report.warn(format!("{off} bones {POSED}"));
    }
    Ok(place)
}

/// Joint to mesh space for each joint; `None` where the file has no
/// usable matrix.
fn binding(doc: &Doc, inverse: usize, count: usize) -> Result<Vec<Option<DMat4>>, Error> {
    let inverse = Accessor::open(doc, inverse, "MAT4")?;
    let bind = |k: usize| {
        let m = DMat4::from_cols_array(&inverse.get(k)?).inverse();
        rigid(&m).map(|_| m)
    };
    Ok((0..count).map(bind).collect())
}

/// World matrix of what the skeleton hangs from: the armature.
fn above(tree: &Tree, skin: &Skin) -> DMat4 {
    let root = skin.joints.first().copied();
    let above = root.and_then(|j| tree.ancestors(j).find(|a| !skin.joints.contains(a)));
    above.map_or(DMat4::IDENTITY, |a| tree.world[a])
}
