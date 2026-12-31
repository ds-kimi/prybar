use glam::{Quat, Vec3};
use prybar_scene::pose;

use crate::model::{made, model};

/// Also through what a model file stores, where roots are turned.
#[test]
fn a_whole_sequence_comes_back_as_it_was() {
    let b = made("\"base\": {\"sequence\": \"Work\"}").unwrap();
    assert_eq!((b.fps, b.seconds(), b.frames.len()), (20.0, 0.5, 11));
    let ir = model();
    for (own, old) in b.frames.iter().zip(&ir.animations[1].frames) {
        for (p, q) in pose::store(&ir.bones, own, None).iter().zip(old) {
            let apart = Vec3::from_array(p.position).distance(Vec3::from_array(q.position));
            let dot = Quat::from_array(p.quat).dot(Quat::from_array(q.quat));
            assert!(apart < 1e-5 && dot.abs() > 1.0 - 1e-6, "{p:?} {q:?}");
        }
    }
    assert!(b.warnings.is_empty());
}

#[test]
fn a_base_can_be_faster_fitted_or_still() {
    let whole = made("\"base\": {\"sequence\": \"work\"}").unwrap();
    let last = |b: &prybar_anim::Baked| b.frames.last().cloned();
    let fast = made("\"base\": {\"sequence\": \"work\", \"speed\": 2}").unwrap();
    assert_eq!((fast.seconds(), fast.fps), (0.25, 20.0));
    assert_eq!(last(&fast), last(&whole));
    let fit = made("\"base\": {\"sequence\": \"work\", \"fit\": true}, \"seconds\": 2").unwrap();
    assert_eq!((fit.seconds(), fit.fps), (2.0, 30.0));
    assert_eq!(last(&fit), last(&whole));
    let still = made("\"base\": {\"sequence\": \"work\", \"frame\": 10}, \"seconds\": 1").unwrap();
    assert_eq!(still.frames[0], still.frames[30]);
    assert_eq!(last(&still), last(&whole));
}
