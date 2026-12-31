use super::SpecInput;
use prybar_anim::Spec;

const FILE: &str = "HIERARCHY\nROOT a\n{\nOFFSET 0 0 0\nCHANNELS 1 Xrotation\n}\nMOTION\n\
                    Frames: 1\nFrame Time: 0.1\n5\n";

fn read(input: &SpecInput) -> std::result::Result<Spec, String> {
    input.read().map_err(|e| e.to_string())
}

fn json(path: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({"v": 1, "name": "a", "base": {"bvh": path}})).unwrap()
}

#[test]
fn the_file_is_found_beside_the_spec_and_nowhere_else() {
    let dir = tempfile::tempdir().unwrap();
    let (spec, clip) = (dir.path().join("a.json"), dir.path().join("a.BVH"));
    std::fs::write(&clip, FILE).unwrap();
    let file = |path: &str| {
        std::fs::write(&spec, json(path)).unwrap();
        read(&SpecInput::File(spec.clone()))
    };
    let text = |path: &str| read(&SpecInput::Text("specs[0]".into(), json(path)));
    assert!(file("a.BVH").unwrap().base.unwrap().clip.is_some());
    assert!(text(clip.to_str().unwrap())
        .unwrap()
        .base
        .unwrap()
        .clip
        .is_some());
    assert!(text("a.BVH").unwrap_err().contains("absolute"));
    assert!(file("b.bvh").unwrap_err().contains("b.bvh"));
    assert!(file("a.json").unwrap_err().contains(".bvh file"));
    if cfg!(windows) {
        for path in [r"\\host\share\a.bvh", r"\??\UNC\host\share\a.bvh"] {
            assert!(file(path).unwrap_err().contains("this computer"));
        }
    }
    std::fs::write(&clip, "secret").unwrap();
    let e = file("a.BVH").unwrap_err();
    assert!(e.contains("line 1") && !e.contains("secret"), "{e}");
}
