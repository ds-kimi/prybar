//! Argument parsing for model references.

use prybar_service::source::ModelRef;
use std::path::PathBuf;

#[test]
fn package_refs_survive_drive_letters() {
    let r = ModelRef::parse(r"C:\games\pak_dir.VPK:models\a.mdl");
    let want = ModelRef::Packed {
        package: PathBuf::from(r"C:\games\pak_dir.VPK"),
        inner: "models/a.mdl".into(),
    };
    assert_eq!(r, want);
    assert_eq!(
        ModelRef::parse(r"C:\m\a.mdl"),
        ModelRef::Path(PathBuf::from(r"C:\m\a.mdl"))
    );
}

#[test]
fn first_package_wins_and_empty_inner_is_root() {
    match ModelRef::parse("a.gma:x.vpk:b.mdl") {
        ModelRef::Packed { package, inner } => {
            assert_eq!(package, PathBuf::from("a.gma"));
            assert_eq!(inner, "x.vpk:b.mdl");
        }
        other => panic!("{other:?}"),
    }
    assert!(
        matches!(ModelRef::parse("a.hfs:"), ModelRef::Packed { inner, .. } if inner.is_empty())
    );
}

#[test]
fn absolute_keeps_the_inner_path() {
    let cwd = std::env::current_dir().unwrap();
    let want = format!("{}:models/x.mdl", cwd.join("a.gma").display());
    assert_eq!(ModelRef::absolute("a.gma:models/x.mdl"), want);
    let plain = ModelRef::absolute("m/x.mdl");
    assert_eq!(PathBuf::from(plain), cwd.join("m/x.mdl"));
}
