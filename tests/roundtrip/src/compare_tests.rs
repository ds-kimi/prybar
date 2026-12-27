use crate::compare::diff;
use crate::metrics::Metrics;

#[test]
fn small_vertex_drift_passes_but_renames_fail() {
    let m = |bones: &[&str], vertices| Metrics {
        bones: bones.iter().map(|b| b.to_string()).collect(),
        vertices,
        sequences: vec![("idle".into(), 1)],
        flexes: 0,
        materials: vec!["a".into()],
        includes: Vec::new(),
        body_parts: vec![("body".into(), 1)],
        lod_triangles: vec![vertices / 3],
        skins: vec![vec!["a".into()]],
        attachments: Vec::new(),
        solids: vec![1],
        bind: vec![[0.0; 3]],
        points: Vec::new(),
    };
    assert!(diff(&m(&["root"], 1000), &m(&["root"], 1015)).is_empty());
    // Vertices and the triangles made from them.
    assert_eq!(diff(&m(&["root"], 1000), &m(&["root"], 1100)).len(), 2);
    let renamed = diff(&m(&["root"], 10), &m(&["hip"], 10));
    assert!(renamed[0].contains("\"root\" vs \"hip\""), "{renamed:?}");
}

#[test]
fn shape_changes_are_named() {
    let base = Metrics {
        bones: vec!["root".into()],
        vertices: 3,
        sequences: Vec::new(),
        flexes: 0,
        materials: Vec::new(),
        includes: Vec::new(),
        body_parts: vec![("body".into(), 2)],
        lod_triangles: vec![100, 50],
        skins: vec![vec!["a".into(), "b".into()]],
        attachments: vec![("eyes".into(), "root".into())],
        solids: vec![1],
        bind: vec![[0.0, 0.0, 1.0]],
        points: vec![("$eyeposition".into(), vec![1.0, 2.0, 3.0])],
    };
    let mut other = base.clone();
    other.bind[0][2] = 1.005;
    assert!(diff(&base, &other).is_empty());
    other.bind[0][2] = f32::NAN;
    assert_eq!(diff(&base, &other).len(), 1);
    other.body_parts[0].1 = 1;
    other.lod_triangles.pop();
    other.skins[0].pop();
    other.attachments.clear();
    other.solids = vec![2];
    other.points[0].1 = vec![-2.0, 1.0, 3.0];
    let found = diff(&base, &other);
    assert_eq!(found.len(), 7, "{found:?}");
}

#[test]
fn lost_hitboxes_are_named_and_an_empty_run_is_no_pass() {
    let hit = ("hitbox on 0".to_owned(), vec![0.0; 6]);
    let with = |points| Metrics {
        bones: Vec::new(),
        vertices: 3,
        sequences: Vec::new(),
        flexes: 0,
        materials: Vec::new(),
        includes: Vec::new(),
        body_parts: Vec::new(),
        lod_triangles: Vec::new(),
        skins: Vec::new(),
        attachments: Vec::new(),
        solids: Vec::new(),
        bind: Vec::new(),
        points,
    };
    let found = diff(&with(vec![hit.clone(), hit.clone()]), &with(vec![hit]));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(!crate::good_enough(crate::args::Mode::Qc, 0, 0));
    assert!(crate::good_enough(crate::args::Mode::Qc, 9, 10));
    assert!(!crate::good_enough(crate::args::Mode::Gltf, 2, 3));
}
