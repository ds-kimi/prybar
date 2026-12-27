use std::collections::HashMap;

use prybar_import::Qc;
use prybar_testkit::models::living;

use crate::moving::folder::{over, Folder};

pub fn folder(files: &[(&str, &str)]) -> Folder {
    let each = files
        .iter()
        .map(|(n, t)| ((*n).to_owned(), (*t).to_owned()));
    Folder(each.collect::<HashMap<_, _>>())
}

/// What cannot be matched is named with its line, and nothing leaves the
/// folder.
#[test]
fn what_does_not_fit_is_said() {
    let qc = "$include \"../shared.qci\"\n$include loop.qci\n\
        $body body a.smd\n$body other b.smd\n$body out ..\\c.smd\n\
        $sequence swing swing.dmx\n$sequence look a.smd\n$sequence gone gone.smd\n";
    let mut files = folder(&[
        ("x.qc", qc),
        ("loop.qci", "$include loop.qci"),
        ("b.smd", "kept"),
    ]);
    let (import, out) = over(&living(), "x.qc", &mut files);
    let names: Vec<&str> = out.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(names, ["x.qc", "loop.qci", "a.smd", "b.smd"]);
    let warned = &import.report.warnings;
    for what in [
        "x.qc line 1: $include \"../shared.qci\" was not read: it is outside",
        "it includes too many files",
        "x.qc line 5: nothing in the file matches \"..\\\\c.smd\"",
        "x.qc line 6: \"swing.dmx\" cannot be written",
        "x.qc line 7: a.smd is already used by x.qc line 3",
        "x.qc line 8: nothing in the file matches \"gone.smd\"",
    ] {
        assert!(
            warned.iter().any(|w| w.contains(what)),
            "{what}\n{warned:#?}"
        );
    }
}

/// The rates a foreign file is read at.
#[test]
fn rates_come_from_the_qc() {
    let qc = "$animation a_walk walk.smd fps 12\n$sequence Walk a_walk loop\n\
        $sequence run {\n run.smd\n fps 24 }\n$sequence idle idle.smd\n";
    let rates = Qc::read("x.qc", &mut folder(&[("x.qc", qc)]))
        .unwrap()
        .rates();
    let of = |name: &str| rates[name];
    assert_eq!((of("walk"), of("run"), of("idle")), (12.0, 24.0, 30.0));
    // A file may name its clip after the `$animation`.
    assert_eq!(rates.get("a_walk"), Some(&12.0));
    // The rate is the animation's: studiomdl keeps the last one said.
    let shared = "$animation a a.smd fps 12
$sequence one a
$sequence two a fps 20
";
    let rates = Qc::read("x.qc", &mut folder(&[("x.qc", shared)]))
        .unwrap()
        .rates();
    let all = ["a", "one", "two"].map(|name| rates[name]);
    assert_eq!(all, [20.0; 3]);
    assert!(Qc::read("y.qc", &mut folder(&[])).is_err());
}

proptest::proptest! {
    /// Any text is only words to look through.
    #[test]
    fn any_text_is_read(text in "(\\$(include|pushd|popd|body|bodygroup|model|lod|sequence|animation) |studio |flexfile |flexpair |eyelid |frame |[{}\"$;#/* \n]|[a-z0-9./\\\\]{1,4} ){0,40}") {
        let mut files = folder(&[("x.qc", &text)]);
        let (_, out) = over(&living(), "x.qc", &mut files);
        proptest::prop_assert_eq!(&out[0].1[..], text.as_bytes());
        proptest::prop_assert!(out.iter().all(|f| !f.0.starts_with('/') && !f.0.contains("..")));
    }
}
