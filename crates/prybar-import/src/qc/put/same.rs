use prybar_mdl::ir::Animation;

/// Whether two animations are one, read twice.
pub fn near(a: &Animation, b: &Animation) -> bool {
    let same = |x: &[f32], y: &[f32]| x.iter().zip(y).all(|(p, q)| (p - q).abs() < 1e-2);
    let mut frames = a.frames.iter().zip(&b.frames);
    a.frames.len() == b.frames.len()
        && frames.all(|(f, g)| {
            let mut poses = f.iter().zip(g);
            poses.all(|(p, q)| {
                let turned = q.quat.map(|c| -c);
                same(&p.position, &q.position) && (same(&p.quat, &q.quat) || same(&p.quat, &turned))
            })
        })
}
