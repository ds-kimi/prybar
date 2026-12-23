use glam::Vec3;
use prybar_mdl::ir::Bone;

use super::Bones;
use crate::report::ImportReport;

/// Warns when the file's skeleton is another size than the other model's,
/// whose animations, hitboxes and collision then no longer fit. An extra
/// scale that only undoes the size of the file is fine.
pub fn check(own: &[Bone], like: &[Bone], bones: &Bones, report: &mut ImportReport) {
    let long = |b: &Bone| Vec3::from_array(b.position).length();
    let pairs = own.iter().zip(&bones.like);
    // A root's position is where the model stands, not a length.
    let pairs = pairs.filter(|(b, _)| b.parent >= 0);
    let pairs = pairs.filter_map(|(b, j)| Some((long(b), long(like.get((*j)?)?))));
    let mut ratios: Vec<f32> = pairs.filter(|p| p.1 > 0.1).map(|p| p.0 / p.1).collect();
    ratios.sort_unstable_by(f32::total_cmp);
    // The middle one: a few moved bones are an edit, not another size.
    let Some(ratio) = ratios.get(ratios.len() / 2) else {
        return;
    };
    if !(0.98..=1.02).contains(ratio) {
        report.warn(format!(
            "The skeleton is {ratio:.2} times the size of the --like model's, whose hitboxes, \
             collision and sequences keep their size and do not fit. Import without --like, or \
             make the file the same size"
        ));
    }
}
