use super::fixtures::{edit, extracted};
use crate::skin::{apply, ApplyOptions, ExtractOptions};

/// Explorer and a prompt take no `\\?\` path.
#[test]
fn apply_tells_paths_that_can_be_pasted() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = extracted(tmp.path(), &ExtractOptions::default());
    edit(&dir, "skin0/b.png", |p| p[0] = 255 - p[0]);
    let out = tmp.path().join("out");
    let r = apply(&dir, &out, &ApplyOptions::default()).unwrap();
    let file = r.built[0].file.to_str().unwrap();
    for told in [r.out.to_str().unwrap(), file, &r.how_to_use[0]] {
        assert!(!told.contains(r"\\?\"), "{told}");
    }
    // Work folders of older versions hold the long form.
    if cfg!(windows) {
        let json = dir.join("skin.json");
        let man = std::fs::read_to_string(&json).unwrap();
        let short = file.replace('\\', r"\\");
        assert!(man.contains(&short), "{man}");
        let long = man.replace(&short, &format!(r"\\\\?\\{short}"));
        std::fs::write(&json, long).unwrap();
        apply(&dir, &out, &ApplyOptions::default()).expect("still its own");
    }
}
