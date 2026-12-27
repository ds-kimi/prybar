use gpui::TestAppContext;
use prybar_service::deps::DepsReport;

use crate::sample;
use crate::state::tests::open;

/// The dependency list of one input goes when another takes its place,
/// also when it arrives only after the change.
#[gpui::test]
fn dependencies_never_outlive_their_input(cx: &mut TestAppContext) {
    let tmp = tempfile::tempdir().expect("tempdir");
    let sample = sample::write(tmp.path()).expect("sample written");
    let state = open(cx, sample.model);
    let report = DepsReport {
        models: vec!["models/sample.mdl".into()],
        files: vec![],
        missing: vec![],
        searched: vec![],
        failures: vec![],
        notes: vec![],
    };
    state.update(cx, |s, cx| {
        s.drop_stale_export();
        s.export.deps = Some(report);
        s.drop_stale_export();
        assert!(s.export.deps.is_some(), "same input keeps it");
        s.batch.folder = Some(tmp.path().to_path_buf());
        s.drop_stale_export();
        assert!(s.export.deps.is_none(), "another input drops it");
        s.find_deps(cx);
        s.batch.folder = None;
    });
    cx.run_until_parked();
    state.read_with(cx, |s, _| assert!(s.export.deps.is_none()));
}
