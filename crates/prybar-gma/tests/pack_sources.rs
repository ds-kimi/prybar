use std::path::Path;

use prybar_gma::{pack, Gma};

fn addon(root: &Path, files: &[&str]) {
    for rel in files {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, rel.as_bytes()).unwrap();
    }
    let json = r#"{"title":"t","type":"tool","tags":["fun"]}"#;
    std::fs::write(root.join("addon.json"), json).unwrap();
}

#[test]
fn os_and_vcs_junk_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("a");
    let junk = [
        "Thumbs.db",
        "lua/desktop.ini",
        ".DS_Store",
        "lua/._x.lua",
        ".git/config.lua",
    ];
    addon(&src, &[&["lua/autorun/a.lua"][..], &junk].concat());
    let out = tmp.path().join("a.gma");
    assert_eq!(pack(&src, &out).unwrap(), 1);
    assert_eq!(
        Gma::open(&out)
            .unwrap()
            .entries
            .iter()
            .map(|e| e.path.clone())
            .collect::<Vec<_>>(),
        ["lua/autorun/a.lua"]
    );
}

#[test]
fn streamed_pack_reads_back_byte_for_byte() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("a");
    addon(&src, &["lua/autorun/a.lua", "materials/b.vmt"]);
    let big = vec![7u8; 300_000];
    std::fs::create_dir_all(src.join("sound")).unwrap();
    std::fs::write(src.join("sound/big.wav"), &big).unwrap();
    let out = tmp.path().join("a.gma");
    assert_eq!(pack(&src, &out).unwrap(), 3);
    let g = Gma::open(&out).unwrap();
    let wav = g
        .entries
        .iter()
        .find(|e| e.path == "sound/big.wav")
        .unwrap();
    assert_eq!(g.read(wav).unwrap(), &big[..]);
}
