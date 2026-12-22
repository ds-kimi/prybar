use super::Fact;
use crate::gltf::read::{name, Glb};

/// With test extras and empties added (`--probe`, see `add_probe` in
/// `scripts/verify/blender_roundtrip.py`).
pub fn probe(raw: &Glb) -> Vec<Fact> {
    let lists = ["scenes", "nodes", "meshes", "materials"];
    let all = lists.iter().all(|l| {
        let (kept, of) = kept(raw, l);
        kept == of
    });
    let animations = kept(raw, "animations").0;
    let object = &raw.json["scenes"][0]["extras"]["probe_object"];
    let python = object.as_str().is_some_and(|s| s.starts_with("{'"));
    let mut out = vec![
        ("extras holding a JSON string survive", all, String::new()),
        ("animation extras are lost", animations == 0, String::new()),
        (
            "mixed extras become Python text",
            python,
            object.to_string(),
        ),
    ];
    out.extend(empties(raw));
    out
}

/// A model without bones gets no probe empties; a lost one is NaN, which
/// fails both checks.
fn empties(raw: &Glb) -> Vec<Fact> {
    if raw.list("skins").is_empty() {
        return Vec::new();
    }
    let shift = |n| shift(raw, n).unwrap_or([f64::NAN; 3]);
    let (root, bone) = (shift("probe:root"), shift("probe:bone"));
    let exact = root.iter().all(|d| d.abs() < 1e-4);
    let along_y = bone[0].abs() < 1e-2 && bone[2].abs() < 1e-2 && bone[1].abs() > 1e-2;
    let far = format!("by {:.3}", bone[1]);
    vec![
        ("empty under the root is exact", exact, String::new()),
        ("empty under a bone shifts along Y", along_y, far),
    ]
}

/// Entries of `list` whose probe string came back byte for byte, of how
/// many had one. Joints and probe empties are bones and added nodes:
/// joints lose nothing we need, the empties never had extras.
fn kept(raw: &Glb, list: &str) -> (usize, usize) {
    const TEXT: &str = r#"{"v": 1, "mixed": [1, "a", null, 2.5], "nested": {"none": null}}"#;
    let had = raw
        .list(list)
        .iter()
        .filter(|i| !name(i).starts_with("probe:"));
    let kept = had.clone().filter(|i| i["extras"]["probe_text"] == TEXT);
    (kept.count(), had.count())
}

/// How far the empty `node` is from where it was put, parent space.
fn shift(raw: &Glb, node: &str) -> Option<[f64; 3]> {
    let found = raw.list("nodes").iter().find(|i| name(i) == node)?;
    let at = |i: usize| found["translation"][i].as_f64();
    Some([at(0)? - 2.0, at(1)? - 3.0, at(2)? - 5.0])
}
