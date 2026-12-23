use prybar_import::DEFAULT_MASS;
use prybar_mdl::ir::{ModelIr, Vec3};
use prybar_testkit::models::living;
use serde_json::json;

use super::whole;
use crate::support::{read, strip_extras, File};

pub fn same_attachments(a: &ModelIr, b: &ModelIr) {
    let names = |m: &ModelIr| -> Vec<_> {
        let each = m.attachments.iter();
        each.map(|a| (a.name.clone(), a.bone, a.flags)).collect()
    };
    assert_eq!(names(a), names(b));
    for (x, y) in a.attachments.iter().zip(&b.attachments) {
        let (p, q) = (x.local.as_flattened(), y.local.as_flattened());
        let near = p.iter().zip(q).all(|(x, y)| (x - y).abs() < 1e-3);
        assert!(near, "{}: {p:?} {q:?}", x.name);
    }
}

/// The corners of each hull, sorted.
pub fn hulls(ir: &ModelIr) -> Vec<Vec<Vec3>> {
    let pieces = ir
        .physics
        .iter()
        .flat_map(|p| &p.solids)
        .flat_map(|s| &s.pieces);
    let corners = pieces.map(|p| {
        let round = |v: &Vec3| v.map(|c| (c * 100.0).round() / 100.0 + 0.0);
        let mut all: Vec<Vec3> = p.triangles.iter().flatten().map(round).collect();
        all.sort_by(|a, b| a.partial_cmp(b).unwrap());
        all.dedup();
        all
    });
    corners.collect()
}

#[test]
fn attachments_and_hulls_come_back() {
    let ir = living();
    let back = read(&whole(&ir)).unwrap().ir;
    same_attachments(&ir, &back);
    let found = hulls(&back);
    // The boxes touch: they are still two hulls of eight corners.
    assert_eq!(found, hulls(&ir));
    assert_eq!(found.iter().map(Vec::len).collect::<Vec<_>>(), [8, 8]);
    let blocks = &back.physics.unwrap().blocks;
    assert_eq!(blocks[1].get("totalmass"), Some("42"));
}

/// Without the properties an attachment's bone is unknown, and said so;
/// one put under a bone in Blender needs none.
#[test]
fn a_lost_bone_is_reported() {
    let mut file = whole(&living());
    strip_extras(&mut file);
    let back = read(&file).unwrap();
    let lost = |w: &&String| w.contains("2 attachments (muzzle, eyes)");
    assert_eq!(
        back.report.warnings.iter().filter(lost).count(),
        1,
        "{:?}",
        back.report
    );
    let blocks = back.ir.physics.unwrap().blocks;
    assert_eq!(blocks[1].get("totalmass"), Some(&*DEFAULT_MASS.to_string()));

    let mut file = File::skinned(["a", "b"], &[([0; 4], [1.0, 0.0, 0.0, 0.0])]);
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    nodes.push(json!({ "name": "attachment:tip", "translation": [0.0, 1.0, 0.0] }));
    nodes[2]["children"] = json!([3]);
    let back = read(&file).unwrap();
    assert_eq!(back.report.warnings, [""; 0]);
    let tip = &back.ir.attachments[0];
    assert_eq!((tip.name.as_str(), tip.bone), ("tip", 1));
    // Bones of a foreign file keep their own axes, here Y up.
    assert!((tip.local[1][3] - 39.37).abs() < 1e-2, "{:?}", tip.local);
}
