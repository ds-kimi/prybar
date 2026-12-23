//! QCs that change their files as they compile, or list them oddly.

use prybar_testkit::models::living;

use super::odd::folder;
use crate::moving::folder::{over, Folder};

/// The warnings and the files of `qc` written over `files`.
fn written(qc: &str, files: &[(&str, &str)]) -> (Vec<String>, Folder) {
    let mut all = folder(files);
    all.0.insert("x.qc".into(), qc.into());
    let (import, out) = over(&living(), "x.qc", &mut all);
    let text = |b: Vec<u8>| String::from_utf8(b).unwrap();
    let out = out.into_iter().map(|(n, b)| (n, text(b))).collect();
    (import.report.warnings, Folder(out))
}

fn said(warned: &[String], what: &str) {
    assert!(
        warned.iter().any(|w| w.contains(what)),
        "{what}\n{warned:#?}"
    );
}

/// The file shows an animation after `LX` or `frames`: the source stays.
#[test]
fn sources_of_changed_animations_stay() {
    let qc = "$animation a \"walk.smd\" LX LY\n$sequence swing a\n\
        $sequence look all.smd frames 40 70\n$scale 2\n$origin 0 0 4\n$body body body.smd\n";
    let (warned, out) = written(qc, &[("walk.smd", "moves")]);
    assert_eq!(out.0["walk.smd"], "moves");
    said(&warned, "1 animations (walk.smd) stay as");
    said(
        &warned,
        "x.qc line 3: \"all.smd\" is not next to the QC: the finished",
    );
    said(&warned, "x.qc line 5: $origin moves or turns");
    // Half the size, which `$scale` doubles again.
    let (_, plain) = written("$body body body.smd\n", &[]);
    let last = |t: &str| -> Vec<f32> {
        let line = t.lines().rev().nth(1).unwrap().split_whitespace();
        line.skip(1).take(3).map(|n| n.parse().unwrap()).collect()
    };
    let (half, full) = (last(&out.0["body.smd"]), last(&plain.0["body.smd"]));
    assert!(full.iter().any(|c| *c != 0.0));
    assert!(half
        .iter()
        .zip(&full)
        .all(|(h, f)| (h * 2.0 - f).abs() < 1e-4));
}

/// Valve's order, and rules shared through a file inside the braces.
#[test]
fn eyelids_first_and_includes_in_braces() {
    let qc = "$model body body.smd {\n eyelid upper_right \"faces\" lowerer 1 0 neutral 0 0 raiser 2 0\n\
        flexfile faces.vta {\n $include \"flexes.qci\"\n } }\n";
    let files = [("flexes.qci", "flex frown frame 3"), ("faces.vta", "lids")];
    let (warned, out) = written(qc, &files);
    assert_eq!((&*out.0["faces.vta"], out.0.len()), ("lids", 4));
    said(&warned, "also holds eyelids");
    let (_, out) = written(&qc.replace("eyelid upper_right \"faces\"", ""), &files);
    assert!(out.0["faces.vta"].contains("time 3 # frown"));
}
