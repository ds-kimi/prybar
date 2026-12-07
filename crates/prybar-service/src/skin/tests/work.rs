use super::fixtures::{edit, extracted, ir};
use super::tree::tree;
use crate::skin::work::{extract_with, manifest};
use crate::skin::{status, ExtractOptions, Level};

#[test]
fn extract_writes_each_texture_once() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = extracted(tmp.path(), &ExtractOptions::default());
    let man = manifest::read(&dir).unwrap();
    let files: Vec<_> = man.textures.iter().map(|t| t.file.as_str()).collect();
    assert_eq!(files, ["skin0/a.png", "skin0/b.png", "skin1/b_alt.png"]);
    let shared = &man.textures[0];
    let users: Vec<_> = shared.uses.iter().map(|u| u.material.as_str()).collect();
    assert_eq!(users, ["a", "a2"]);
    assert_eq!(man.families[1].files, ["skin0/a.png", "skin1/b_alt.png"]);
    assert_eq!(man.families[1].materials, ["a2", "b_alt", "glass"]);
    assert_eq!(shared.uv_template.as_deref(), Some("skin0/a_uv.png"));
    for f in files.iter().chain(["skin0/a_uv.png"].iter()) {
        let img = image::open(dir.join(f)).unwrap();
        assert_eq!((img.width(), img.height()), (8, 8), "{f}");
    }
    assert_eq!(man.materials.len(), 4, "glass has no VMT");
    assert!(man.materials[1].text.starts_with("// stock"));
}

#[test]
fn extract_all_maps_and_refusals() {
    let tmp = tempfile::tempdir().unwrap();
    let o = ExtractOptions {
        all_maps: true,
        ..Default::default()
    };
    let dir = extracted(tmp.path(), &o);
    let man = manifest::read(&dir).unwrap();
    assert!(man.textures.iter().any(|t| t.file == "skin0/a_bumpmap.png"));
    let (sources, _) = tree(tmp.path());
    let again = extract_with(&ir(), &sources, "m.mdl", &dir, &o).unwrap_err();
    assert!(again.to_string().contains("overwrite"), "{again}");
    let o = ExtractOptions {
        overwrite: true,
        ..o
    };
    extract_with(&ir(), &sources, "m.mdl", &dir, &o).unwrap();
    let busy = tmp.path().join("g1");
    let err = extract_with(&ir(), &sources, "m.mdl", &busy, &o).unwrap_err();
    assert!(err.to_string().contains("not empty"), "{err}");
}

#[test]
fn status_reports_changes_and_problems() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = extracted(tmp.path(), &ExtractOptions::default());
    assert!(status(&dir).unwrap().changed.is_empty());
    edit(&dir, "skin0/b.png", |p| p[0] = 255);
    edit(&dir, "skin1/b_alt.png", |p| p[3] = 10);
    let wide = image::RgbaImage::new(6, 3);
    wide.save(dir.join("skin0/a.png")).unwrap();
    let s = status(&dir).unwrap();
    let levels: Vec<Vec<Level>> = (s.changed.iter())
        .map(|f| f.problems.iter().map(|p| p.level).collect())
        .collect();
    let (e, w) = (Level::Error, Level::Warning);
    assert_eq!(levels, [vec![e, w], vec![], vec![w]]);
    assert!(s.changed[2].problems[0].message.contains("envmap_mask"));
    assert!(!s.ok);
    std::fs::remove_file(dir.join("skin0/a.png")).unwrap();
    let s = status(&dir).unwrap();
    assert_eq!((s.missing.len(), s.changed.len(), s.ok), (1, 2, true));
}
