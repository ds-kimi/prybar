use super::joined::joined;
use prybar_scene::mesh::{build, Pick};
use prybar_scene::pose;

/// Both are drawn as each would be alone, at the same time.
#[test]
fn two_models_keep_their_own_shapes() {
    let (mut ir, other) = two();
    let alone = |ir: &_, seq| {
        let world = pose::compose(&other.bones, &pose::sample(ir, seq, 1.0).unwrap());
        world.last().unwrap().w_axis
    };
    let (own, first) = (alone(&other, 0), ir.bones.len());
    let was = build(&ir, &Pick::default()).unwrap();
    joined(&mut ir, 0, (&other, Some(0))).unwrap();
    let world = pose::compose(&ir.bones, &pose::sample(&ir, 0, 1.0).unwrap());
    assert!(world.last().unwrap().w_axis.distance(own) < 1e-4);
    let scene = build(&ir, &Pick::default()).unwrap();
    assert_eq!(scene.triangles(), was.triangles() * 2);
    let new = &scene.parts[was.parts.len()..];
    assert!(new.iter().all(|p| p.material >= other.materials.len()));
    let bones = scene.weights[was.weights.len()..].iter().flatten();
    assert!(bones
        .filter(|w| w.1 > 0.0)
        .all(|w| usize::from(w.0) >= first));
}

/// Without a spec a bone goes where the one of its name goes.
#[test]
fn bones_of_one_name_go_together() {
    let (mut ir, other) = two();
    let first = ir.bones.len();
    joined(&mut ir, 0, (&other, None)).unwrap();
    let world = pose::compose(&ir.bones, &pose::sample(&ir, 0, 1.0).unwrap());
    for i in 0..first {
        assert!(world[i].abs_diff_eq(world[first + i], 1e-4), "{i}");
    }
}

#[test]
fn too_many_bones_are_refused() {
    let (mut ir, mut other) = two();
    other.bones = vec![other.bones[0].clone(); 255];
    let why = joined(&mut ir, 0, (&other, None)).unwrap_err();
    assert!(why.contains("at most 256"), "{why}");
}

fn two() -> (prybar_mdl::ModelIr, prybar_mdl::ModelIr) {
    let ir = prybar_testkit::models::animated();
    (ir.clone(), ir)
}
