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
