use prybar_mdl::ir::ModelIr;

const NEAR: f32 = 1e-4;

pub fn near(what: &str, a: &[f32], b: &[f32]) {
    let ok = a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < NEAR);
    assert!(ok, "{what}: {a:?} vs {b:?}");
}

pub fn same_bones(a: &ModelIr, b: &ModelIr) {
    let names = |m: &ModelIr| -> Vec<(String, i32)> {
        m.bones.iter().map(|b| (b.name.clone(), b.parent)).collect()
    };
    assert_eq!(names(a), names(b));
    for (x, y) in a.bones.iter().zip(&b.bones) {
        near(&x.name, &x.position, &y.position);
        let dot: f32 = x.quat.iter().zip(&y.quat).map(|(p, q)| p * q).sum();
        assert!(
            dot.abs() > 1.0 - 1e-6,
            "{}: {:?} vs {:?}",
            x.name,
            x.quat,
            y.quat
        );
        let (p, q) = (x.pose_to_bone.as_flattened(), y.pose_to_bone.as_flattened());
        near(&x.name, p, q);
    }
}
