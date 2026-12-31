use glam::Vec3;
use proptest::prelude::*;

use super::body::{body, made, path, LEFT, RIGHT};
use crate::model::bone;

fn place() -> impl Strategy<Value = Vec3> {
    let n = || -1.0f32..1.0;
    let way = (n(), n(), n()).prop_map(|(x, y, z)| Vec3::new(x, y, z));
    let way = way.prop_filter("a direction", |v| v.length() > 0.1);
    (way, 1.5f32..18.9).prop_map(|(way, far)| way.normalize() * far)
}

proptest! {
    /// Wherever it is asked within its length: there within 0.01, bones as
    /// long as they were, and the elbow bent as before.
    #[test]
    fn an_arm_gets_there(off in place()) {
        let ir = body();
        let root = Vec3::from_array(ir.bones[LEFT[0]].position);
        let at = root + off;
        let b = made(&ir, &format!(
            "\"seconds\": 1, \"reach\": [{{\"bone\": \"L Hand\", \"at\": [{}, {}, {}], \"from\": 0.5}}]",
            at.x, at.y, at.z,
        )).unwrap();
        prop_assert!(b.warnings.is_empty(), "{:?}", b.warnings);
        let [up, low, hand] = LEFT.map(|i| path(&ir, &b, i));
        for f in 0..up.len() {
            prop_assert!((up[f].0.distance(low[f].0) - 10.0).abs() < 1e-3);
            prop_assert!((low[f].0.distance(hand[f].0) - 9.0).abs() < 1e-3);
            // The forearm turns around +z or -z of the upper arm, as at rest.
            let bend = up[f].1.inverse() * (hand[f].0 - low[f].0);
            prop_assert!(bend.y < 1e-3, "{bend}");
        }
        prop_assert!(hand[15].0.distance(at) < 0.01 && hand[30].0.distance(at) < 0.01);
    }

    /// Five bones do the same.
    #[test]
    fn a_long_row_gets_there(off in place()) {
        let mut ir = body();
        let first = ir.bones.len();
        for i in 0..6 {
            let parent = if i == 0 { -1 } else { (first + i - 1) as i32 };
            ir.bones.push(bone(&format!("row{i}"), parent, [4.0, 0.0, 0.0], [0.0; 3]));
        }
        let at = Vec3::new(4.0, 0.0, 0.0) + off;
        let b = made(&ir, &format!(
            "\"seconds\": 1, \"reach\": [{{\"bone\": \"row5\", \"root\": \"row0\", \
             \"at\": [{}, {}, {}], \"from\": 0.5}}]",
            at.x, at.y, at.z,
        )).unwrap();
        let end = path(&ir, &b, first + 5);
        prop_assert!(end[15].0.distance(at) < 0.01, "{} {:?}", end[15].0, b.warnings);
        let rows: Vec<_> = (0..6).map(|i| path(&ir, &b, first + i)).collect();
        for w in rows.windows(2) {
            prop_assert!((w[0][15].0.distance(w[1][15].0) - 4.0).abs() < 1e-3);
        }
    }
}

#[test]
fn too_far_says_by_how_much() {
    let ir = body();
    let ask = |x: f32| {
        format!("\"seconds\": 1, \"reach\": [{{\"bone\": \"R Hand\", \"at\": [{x}, 0, 0]}}]")
    };
    let b = made(&ir, &ask(-29.0)).unwrap();
    let why = &b.warnings[0];
    assert!(
        why.contains("3.00 units short") && why.contains("R UpperArm"),
        "{why}"
    );
    // Straight, and no longer than it is.
    let hand = path(&ir, &b, RIGHT[2])[0].0;
    assert!(hand.distance(Vec3::new(-26.0, 0.0, 0.0)) < 1e-3);
    let b = made(&ir, &ask(-7.0)).unwrap();
    assert!(b.warnings[0].contains("1.00 units short"));
}
