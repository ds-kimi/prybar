use prybar_service::import::{import, ImportOptions};
use prybar_service::ExitCode;

use super::folder::{glb, options, run};

#[test]
fn an_untouched_project_is_written_again() {
    let dir = tempfile::tempdir().unwrap();
    let file = glb(dir.path(), "crate");
    let mut opts = options(dir.path());
    run(&[&file], &opts);
    opts.name = Some("Models\\Props/New".into());
    let report = run(&[&file], &opts);
    assert_eq!(report.models[0].modelname, "props/new.mdl");
    assert!(report.models[0].qc.ends_with("new.qc"));
}

#[test]
fn options_that_cannot_work_write_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let files = [glb(dir.path(), "a"), glb(dir.path(), "b")];
    type Set = fn(&mut ImportOptions);
    let cases: [(usize, Set); 6] = [
        (2, |o| o.name = Some("x".into())),
        (2, |o| o.like = Some("x.qc".into())),
        (1, |o| o.compile = true),
        (1, |o| o.fps = Some(0.0)),
        (1, |o| o.name = Some("../".into())),
        (1, |o| o.name = Some("a\"b".into())),
    ];
    for (i, (count, set)) in cases.into_iter().enumerate() {
        let mut opts = options(dir.path());
        set(&mut opts);
        let done = import(&files[..count], &opts, &|_| ());
        let code = done.map(|_| ()).unwrap_err().exit_code();
        assert_eq!(code, ExitCode::Usage, "case {i}");
    }
    assert!(!dir.path().join("out").exists());
}

/// A QC kept outside the output folder may change and be copied again.
#[test]
fn a_qc_kept_elsewhere_is_copied_each_time() {
    let dir = tempfile::tempdir().unwrap();
    let file = glb(dir.path(), "crate");
    let mut opts = options(dir.path());
    let made = run(&[&file], &opts).models.remove(0);
    let text = std::fs::read_to_string(&made.qc).unwrap();
    let other = dir.path().join("work.qc");
    opts.like = Some(other.display().to_string());
    opts.out = dir.path().join("other");
    for line in ["// one", "// two"] {
        std::fs::write(&other, format!("{line}\n{text}")).unwrap();
        let report = run(&[&file], &opts);
        let done = std::fs::read_to_string(&report.models[0].qc).unwrap();
        assert!(done.starts_with(line));
    }
    // An include counts as much as the QC, whatever it is called.
    std::fs::write(&other, format!("$include common.inc\n{text}")).unwrap();
    std::fs::write(dir.path().join("common.inc"), "// shared").unwrap();
    let report = run(&[&file], &opts);
    let copy = report.models[0].out_dir.join("common.inc");
    std::fs::write(&copy, "// mine").unwrap();
    assert_eq!(run(&[&file], &opts).failures.len(), 1);
    assert_eq!(std::fs::read(&copy).unwrap(), b"// mine");
}
