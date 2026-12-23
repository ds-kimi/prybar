use prybar_mdl::ir::ModelIr;

/// Makes everything the QC's files hold `by` times its size.
pub fn scale(ir: &mut ModelIr, by: f32) {
    if by == 1.0 {
        return;
    }
    let grow = |p: &mut [f32; 3]| p.iter_mut().for_each(|c| *c *= by);
    for bone in &mut ir.bones {
        grow(&mut bone.position);
        bone.pose_to_bone.iter_mut().for_each(|row| row[3] *= by);
    }
    for model in ir.body_parts.iter_mut().flat_map(|p| &mut p.models) {
        model
            .vertices
            .iter_mut()
            .for_each(|v| grow(&mut v.position));
        let flexes = model.meshes.iter_mut().flat_map(|m| &mut m.flexes);
        let moved = flexes.flat_map(|f| &mut f.deltas);
        moved.for_each(|d| grow(&mut d.position));
    }
    let frames = ir.animations.iter_mut().flat_map(|a| &mut a.frames);
    frames.flatten().for_each(|p| grow(&mut p.position));
    let solids = ir.physics.iter_mut().flat_map(|p| &mut p.solids);
    let pieces = solids.flat_map(|s| &mut s.pieces);
    let corners = pieces.flat_map(|p| p.triangles.iter_mut().flatten());
    corners.for_each(grow);
}
