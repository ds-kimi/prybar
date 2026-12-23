use prybar_mdl::ir::ModelIr;
use prybar_testkit::models::{flexed, living};

use super::{merged, whole};
use crate::support::{read, same};

/// Where and how far each flex moves, by name.
pub fn moved(ir: &ModelIr) -> Vec<(String, [f32; 3], [f32; 3])> {
    let round = |v: [f32; 3]| v.map(|c| (c * 1e3).round() / 1e3 + 0.0);
    let mut out = Vec::new();
    let models = ir.body_parts.iter().flat_map(|p| &p.models);
    for (model, mesh) in models.flat_map(|m| m.meshes.iter().map(move |mesh| (m, mesh))) {
        for flex in &mesh.flexes {
            for d in &flex.deltas {
                let at = mesh.vertex_offset as usize + usize::from(d.index);
                let name = ir.flex_descs[flex.desc as usize].clone();
                out.push((name, round(model.vertices[at].position), round(d.position)));
            }
        }
    }
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    // The two materials of the quad each keep a copy of a shared vertex.
    out.dedup();
    out
}

#[test]
fn flexes_come_back() {
    let mut ir = flexed();
    ir.body_parts[0].base = 1;
    let back = read(&whole(&ir)).unwrap().ir;
    same(&ir, &back);
    assert_eq!(back.flex_descs, ir.flex_descs);
    assert_eq!(moved(&back), moved(&ir));
    // Nothing drives them in the file, so each used one gets a slider.
    let names: Vec<_> = back
        .flex_controllers
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names, ["smile"]);
    assert_eq!((back.flex_rules.len(), back.flex_rules[0].flex), (1, 1));
}

/// A rule is an expression: `smile-left` would subtract.
#[test]
fn names_a_rule_can_hold() {
    for (drawn, name) in [
        ("smile-left", "smile_left"),
        ("Blink.L", "Blink_L"),
        ("1_open", "shape_1_open"),
    ] {
        let mut ir = flexed();
        ir.body_parts[0].base = 1;
        ir.flex_descs[1] = drawn.into();
        let back = read(&whole(&ir)).unwrap().ir;
        assert!(back.flex_descs.iter().any(|d| d == name), "{drawn}");
        assert_eq!(back.flex_controllers[0].name, name);
        // The model it came from keeps its own spelling.
        let back = merged(&whole(&ir), &ir).ir;
        assert_eq!(back.flex_descs, ir.flex_descs);
    }
}

/// The halves of a stereo flex are two shape keys, each with its share.
#[test]
fn stereo_flexes_become_two() {
    let back = read(&whole(&living())).unwrap().ir;
    let moved = moved(&back);
    let of = |name: &str| -> Vec<f32> {
        let mine = moved.iter().filter(|m| m.0 == name);
        mine.map(|m| m.2[0]).collect()
    };
    let near = |a: Vec<f32>, b: [f32; 2]| {
        assert!(
            a.len() == 2 && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3),
            "{a:?}"
        );
    };
    near(of("smileL"), [1.0, 3.0 * 127.0 / 255.0]);
    near(of("smileR"), [3.0 * 128.0 / 255.0, 2.0]);
    assert_eq!(of("frown"), [-1.0]);
}
