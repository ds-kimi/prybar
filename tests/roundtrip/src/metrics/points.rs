use prybar_mdl::ModelIr;

/// Every place the QC gives in numbers. In model space, or for
/// attachments and hitboxes in that of their bone.
pub fn points(ir: &ModelIr) -> Vec<(String, Vec<f32>)> {
    let ends = |min: [f32; 3], max: [f32; 3]| [min, max].concat();
    let mut out = vec![
        ("$illumposition".to_owned(), ir.illum_position.to_vec()),
        ("$eyeposition".to_owned(), ir.eye_position.to_vec()),
        ("$bbox".to_owned(), ends(ir.hull_min, ir.hull_max)),
        ("$cbox".to_owned(), ends(ir.view_min, ir.view_max)),
    ];
    for hit in ir.hitbox_sets.iter().flat_map(|s| &s.hitboxes) {
        out.push((format!("hitbox on {}", hit.bone), ends(hit.min, hit.max)));
    }
    // Whole transforms: a turn alone moves no origin.
    for a in &ir.attachments {
        let point = (format!("attachment {}", a.name), a.local.concat());
        // studiomdl keeps one of two that are the same (vortigaunt).
        if !out.contains(&point) {
            out.push(point);
        }
    }
    out
}

/// As the game compares them: without case and with `/`.
pub fn includes(ir: &ModelIr) -> Vec<String> {
    let path = |m: &prybar_mdl::ir::IncludeModel| m.path.to_ascii_lowercase().replace('\\', "/");
    ir.include_models.iter().map(path).collect()
}
