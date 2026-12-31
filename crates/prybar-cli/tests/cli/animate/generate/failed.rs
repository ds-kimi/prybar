use super::generate;
use crate::fixture::{json, model};
use tempfile::tempdir;

#[test]
fn what_is_wrong_is_told() {
    let tmp = tempdir().unwrap();
    let why = |args: &[&str], code: i32| {
        let r = json(generate(tmp.path(), "waves", args), code);
        r["error"]["message"].as_str().unwrap().to_owned()
    };
    assert!(why(&["--seconds", "11"], 2).starts_with("seconds: "));
    assert!(why(&["--seconds", "nan"], 2).starts_with("seconds: "));
    assert!(why(&["--seeds", "0"], 2).starts_with("seeds: "));
    assert!(why(&["--path", "0,0"], 2).starts_with("path: "));
    assert!(why(&["--name", "../x"], 2).starts_with("name: "));
    // A thing without legs.
    let mdl = model(tmp.path(), "a");
    assert_eq!(why(&["--like", "none.mdl"], 3), "not found: none.mdl");
    assert!(why(&["--like", mdl.to_str().unwrap()], 4).contains("leg"));
    assert!(
        !tmp.path().join("m.gguf.args").exists(),
        "asked first, made after"
    );
}

/// The clips before stay, and are told.
#[test]
fn a_failure_in_the_middle_keeps_the_rest() {
    let tmp = tempdir().unwrap();
    let r = json(generate(tmp.path(), "waves", &["--seed", "11"]), 7);
    let seeds = r["clips"].as_array().unwrap().iter().map(|c| &c["seed"]);
    assert_eq!(seeds.collect::<Vec<_>>(), [11, 12]);
    assert_eq!(r["failures"][0]["input"], "seed 13");
    let why = r["failures"][0]["error"].as_str().unwrap();
    assert!(why.ends_with("bad luck"), "{why}");
    let r = json(generate(tmp.path(), "waves", &["--seed", "13"]), 6);
    assert_eq!(r["clips"].as_array().unwrap().len(), 0);
}

#[test]
fn an_old_strip_does_not_stay_beside_a_new_clip() {
    let tmp = tempdir().unwrap();
    let png = tmp.path().join("out/waves_s1.png");
    std::fs::create_dir(tmp.path().join("out")).unwrap();
    std::fs::write(&png, "old").unwrap();
    json(generate(tmp.path(), "waves", &["--seeds", "1"]), 2);
    assert!(png.exists());
    json(
        generate(tmp.path(), "waves", &["--seeds", "1", "--overwrite"]),
        0,
    );
    assert!(!png.exists());
    // One that cannot be read replaces nothing.
    let bvh = tmp.path().join("out/waves_s1.bvh");
    let good = std::fs::read(&bvh).unwrap();
    std::fs::write(&png, "new").unwrap();
    let args = ["--seeds", "1", "--overwrite", "--seconds", "0.5"];
    let r = json(generate(tmp.path(), "waves", &args), 6);
    let why = r["failures"][0]["error"].as_str().unwrap();
    assert!(why.contains("waves_s1.unreadable.bvh"), "{why}");
    assert!(png.exists() && std::fs::read(&bvh).unwrap() == good);
}
