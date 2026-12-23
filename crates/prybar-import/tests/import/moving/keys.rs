// limits: allow fns -- three helpers only these two tests use
use prybar_import::Import;
use serde_json::json;

use crate::support::{read, File};

/// Two joints a meter apart; `path` of the second goes through `values`
/// at `times`.
fn keyed((times, values): (&[f32], &[f32]), path: &str, how: &str) -> File {
    let mut file = File::skinned(["a", "b"], &[([0; 4], [1.0, 0.0, 0.0, 0.0])]);
    let input = file.floats(times, "SCALAR");
    let kind = if path == "rotation" { "VEC4" } else { "VEC3" };
    let output = file.floats(values, kind);
    file.json["animations"] = json!([{ "name": "wave",
        "samplers": [{ "input": input, "output": output, "interpolation": how }],
        "channels": [{ "sampler": 0, "target": { "node": 2, "path": path } }],
    }]);
    file
}

/// Height of the second bone over the first, in meters, per frame.
fn heights(back: &Import) -> Vec<f32> {
    let frames = &back.ir.animations[0].frames;
    let up = |p: &prybar_mdl::ir::Pose| p.position.iter().map(|c| c * c).sum::<f32>().sqrt();
    frames.iter().map(|f| up(&f[1]) * 0.0254).collect()
}

fn near(a: &[f32], b: &[f32]) {
    let ok = a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4);
    assert!(ok, "{a:?} {b:?}");
}

/// Blender starts at frame 1; the clip starts at its first key.
#[test]
fn every_way_between_keys() {
    let times = [1.0 / 30.0, 5.0 / 30.0];
    let line = (&times[..], &[0.0, 1.0, 0.0, 0.0, 3.0, 0.0][..]);
    let back = read(&keyed(line, "translation", "LINEAR")).unwrap();
    near(&heights(&back), &[1.0, 1.5, 2.0, 2.5, 3.0]);
    let back = read(&keyed(line, "translation", "STEP")).unwrap();
    near(&heights(&back), &[1.0, 1.0, 1.0, 1.0, 3.0]);
    let mut cubic = [0.0; 18];
    (cubic[4], cubic[13]) = (1.0, 3.0);
    let back = read(&keyed((&times, &cubic), "translation", "CUBICSPLINE")).unwrap();
    near(&heights(&back), &[1.0, 1.3125, 2.0, 2.6875, 3.0]);
}

/// What Source has no way to play is said once per animation.
#[test]
fn scale_and_objects_are_reported() {
    let times = [0.0, 0.1];
    let grow = (&times[..], &[1.0, 1.0, 1.0, 2.0, 2.0, 2.0][..]);
    let mut file = keyed(grow, "scale", "LINEAR");
    let warned = |file: &File, what: &str| {
        let report = read(file).unwrap().report;
        let found = report.warnings.iter().filter(|w| w.contains(what));
        assert_eq!(found.count(), 1, "{what}: {:?}", report.warnings);
    };
    warned(&file, "scales bones");
    file.json["animations"][0]["channels"][0]["target"]["node"] = json!(0);
    warned(&file, "moves objects");
    warned(&file, "moves no bone");
    file.json["animations"][0]["channels"][0]["target"] = json!({ "path": "weights", "node": 0 });
    warned(&file, "animates shape keys");
    let still = keyed((&times, &[1.0; 6]), "scale", "LINEAR");
    assert_eq!(read(&still).unwrap().report.warnings, [""; 0]);
}
