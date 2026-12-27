mod changes;
mod fixed;
mod groups;
mod hulls;
mod names;
pub mod odd;
mod words;

use prybar_testkit::models::living;

use crate::moving::folder::{decompiled, over, Folder};

/// The same words, and numbers a hair apart.
fn alike(a: &str, b: &str) -> bool {
    let near = |(a, b): (&str, &str)| match (a.parse::<f64>(), b.parse::<f64>()) {
        (Ok(x), Ok(y)) => (x - y).abs() < 1e-3,
        _ => a == b,
    };
    let (a, b) = (a.split_whitespace(), b.split_whitespace());
    a.clone().count() == b.clone().count() && a.zip(b).all(near)
}

/// A decompile, its export, and back over its own QC: the same files,
/// the QC byte for byte, whole or in parts.
#[test]
fn an_untouched_export_writes_the_same_project() {
    for split in [false, true] {
        let ir = living();
        let mut folder = decompiled(&ir, split);
        let (import, out) = over(&ir, "living.qc", &mut folder);
        // LOD 1 and the blend's second half stay next to the QC.
        assert_eq!(import.report.warnings, [""; 0]);
        let mut names: Vec<&str> = out.iter().map(|f| f.0.as_str()).collect();
        let mut all: Vec<&str> = folder.0.keys().map(String::as_str).collect();
        names.sort_unstable();
        all.sort_unstable();
        assert_eq!(names, all);
        for (name, data) in &out {
            let (new, old) = (String::from_utf8_lossy(data), &folder.0[name]);
            if name.contains(".qc") {
                assert_eq!(&new, old, "{name}");
            } else if ["a_swing.smd", "a_offset.smd"].contains(&name.as_str()) {
                assert!(alike(&new, old), "{name}\n{new}\n{old}");
            }
        }
        assert_eq!(import.ir.name, "test/living.mdl");
    }
}

/// One flex pair, a gap in the frames, an odd folder, no endings.
const QC: &str = r#"$modelname "props\new.mdl"
$cdmaterials models\new // here
$model face "Meshes\Head" {
  flexfile faces { defaultflex frame 0
    flexpair smile 1 frame 2
    flex frown frame 4 }
}
$lod 10 {
  replacemodel meshes\head.smd far.smd }
$sequence Swing anims/walk fps 15 loop
$collisionmodel hull.smd { $mass 3 $concave }
"#;

/// The import lands in the files the QC names, whatever they are called.
#[test]
fn a_hand_written_qc() {
    let folder = [("odd.qc".to_owned(), QC.to_owned())];
    let (import, out) = over(&living(), "odd.qc", &mut Folder(folder.into()));
    let wanted = [
        ("odd.qc", QC),
        ("Meshes/Head.smd", "triangles"),
        ("far.smd", "triangles"),
        ("anims/walk.smd", "time 2"),
        ("hull.smd", "phy"),
        ("faces.vta", "time 4 # frown"),
    ];
    for (name, has) in wanted {
        let found = out.iter().find(|f| f.0 == name);
        let text = String::from_utf8_lossy(&found.unwrap_or_else(|| panic!("{name}")).1);
        assert!(text.contains(has), "{name}: {text}");
        if name == "faces.vta" {
            // Moved by 3, half of it in each half of the pair.
            let shape = text.rsplit("# smileR+smileL").next().unwrap();
            assert!(shape.contains("\n  2 3.000000 "), "{shape}");
        }
    }
    assert_eq!(out.len(), wanted.len());
    let header = (import.ir.name.as_str(), &import.ir.material_dirs[..]);
    assert_eq!(header, ("props/new.mdl", &["models/new".to_owned()][..]));
    let warned = &import.report.warnings;
    assert_eq!(warned.len(), 1);
    assert!(warned[0].contains("the animations delta, post, look"));
}
