use super::fixtures::{edit, extracted};
use crate::skin::{apply, ApplyMode, ApplyOptions, ExtractOptions};
use prybar_vtf::Vtf;
use std::path::Path;

/// Red, alpha kept.
const RED: fn(&mut image::Rgba<u8>) = |p| {
    (p[0], p[1], p[2]) = (255, 0, 0);
};

#[test]
fn replace_builds_like_the_original() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = extracted(tmp.path(), &ExtractOptions::default());
    edit(&dir, "skin0/b.png", RED);
    image::RgbaImage::new(6, 6)
        .save(dir.join("skin0/a.png"))
        .unwrap();
    let out = tmp.path().join("out");
    let r = apply(&dir, &out, &ApplyOptions::default()).unwrap();
    let paths: Vec<_> = r.built.iter().map(|b| b.path.as_str()).collect();
    assert_eq!(paths, ["materials/models/t/b.vtf"]);
    assert_eq!((r.unchanged, r.skipped.len()), (1, 1));
    assert!(r.skipped[0].reason.contains("power of two"));
    let vtf = Vtf::parse(std::fs::read(out.join(paths[0])).unwrap()).unwrap();
    assert_eq!((vtf.format_name(), vtf.header.minor), ("BGRA8888", 4));
    let img = vtf.decode(0).unwrap();
    assert_eq!(
        &img.rgba[..4],
        &[255, 0, 0, 200],
        "colour changed, alpha kept"
    );
    assert!(r.how_to_use[0].contains("--with"));
    apply(&dir, &out, &ApplyOptions::default()).expect("its own files are replaced");
    let again = ExtractOptions {
        overwrite: true,
        ..Default::default()
    };
    edit(&extracted(tmp.path(), &again), "skin0/b.png", RED);
    apply(&dir, &out, &ApplyOptions::default()).expect("still its own after extract");
}

#[test]
fn foreign_files_need_force() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = extracted(tmp.path(), &ExtractOptions::default());
    edit(&dir, "skin1/b_alt.png", RED);
    let out = tmp.path().join("out");
    let target = out.join("materials/models/t/b_alt.vtf");
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(&target, b"someone else's").unwrap();
    let err = apply(&dir, &out, &ApplyOptions::default()).unwrap_err();
    assert!(err.to_string().contains("force"), "{err}");
    assert_eq!(std::fs::read(&target).unwrap(), b"someone else's");
    let o = ApplyOptions {
        force: true,
        ..Default::default()
    };
    apply(&dir, &out, &o).unwrap();
    let vtf = Vtf::parse(std::fs::read(&target).unwrap()).unwrap();
    assert_eq!(vtf.format_name(), "DXT1");
    let man = std::fs::read_to_string(dir.join("skin.json")).unwrap();
    std::fs::write(
        dir.join("skin.json"),
        man.replace("materials/models/t/b_alt", "materials/../../b_alt"),
    )
    .unwrap();
    let escape = apply(&dir, &out, &o).unwrap_err();
    assert!(escape.to_string().contains("not a path under"), "{escape}");
    let pkg = apply(&dir, &tmp.path().join("x.gma"), &o).unwrap_err();
    assert!(pkg.to_string().contains("addon folder"), "{pkg}");
}

/// Paints `a` and `b`, builds variants named `red`.
fn variants(tmp: &Path) -> (std::path::PathBuf, crate::skin::ApplyReport) {
    let dir = extracted(tmp, &ExtractOptions::default());
    edit(&dir, "skin0/b.png", RED);
    edit(&dir, "skin0/a.png", RED);
    let o = ApplyOptions {
        mode: ApplyMode::Variant,
        suffix: Some("Red".into()),
        force: false,
    };
    let r = apply(&dir, &tmp.join("out"), &o).unwrap();
    (dir, r)
}

#[test]
fn variant_writes_new_names() {
    let tmp = tempfile::tempdir().unwrap();
    let (dir, r) = variants(tmp.path());
    let t = "materials/models/t/";
    let mut paths: Vec<_> = r.built.iter().map(|b| b.path.replace(t, "")).collect();
    paths.sort();
    let want = [
        "a2_red.vmt",
        "a_red.vmt",
        "b_red.vmt",
        "b_red.vtf",
        "shared_red.vtf",
    ];
    assert_eq!(paths, want);
    let vmt = std::fs::read_to_string(r.out.join(t).join("b_red.vmt")).unwrap();
    assert!(vmt.starts_with("// stock"), "{vmt}");
    assert!(vmt.contains("$basetexture models/t/b_red\n"), "{vmt}");
    let qc = r.qc.unwrap();
    assert!(qc.contains("{ \"a_red\" \"b_red\" \"glass\" }"), "{qc}");
    assert!(r.how_to_use[0].contains("SetSubMaterial(0, \"models/t/a_red\")"));
    let o = ApplyOptions {
        mode: ApplyMode::Variant,
        suffix: Some("no way".into()),
        force: false,
    };
    assert!(apply(&dir, &r.out, &o).is_err());
}
