//! Export and render follow `$includemodel` for sequences: a missing
//! include is a note, a cycle ends, `no_includes` skips the lookup.

use super::tree::tree;
use prybar_service::model::{export, render, ExportOptions, RenderOptions};

fn export_box(root: &std::path::Path, no_includes: bool) -> prybar_service::model::ExportedModel {
    let opts = ExportOptions {
        out: root.join("out"),
        no_includes,
        ..Default::default()
    };
    let arg = root.join("models/test/box.mdl").display().to_string();
    let mut r = export(&[arg], &opts, &|_| {}).unwrap();
    assert!(r.failures.is_empty(), "{:?}", r.failures);
    r.models.remove(0)
}

#[test]
fn export_follows_includes_through_a_cycle_and_notes_a_missing_one() {
    let tmp = tempfile::tempdir().unwrap();
    tree(tmp.path());
    // inc.mdl includes box.mdl back and has no sequences: nothing added.
    let m = export_box(tmp.path(), false);
    assert!(m.included.is_empty(), "{:?}", m.included);
    assert!(
        !m.notes.iter().any(|n| n.contains("$includemodel")),
        "{:?}",
        m.notes
    );
    std::fs::remove_file(tmp.path().join("models/test/inc.mdl")).unwrap();
    let m = export_box(tmp.path(), false);
    let note = m
        .notes
        .iter()
        .find(|n| n.contains("$includemodel models/test/inc.mdl"));
    assert!(
        note.is_some_and(|n| n.contains("not found")),
        "{:?}",
        m.notes
    );
    let m = export_box(tmp.path(), true);
    assert!(
        !m.notes.iter().any(|n| n.contains("$includemodel")),
        "{:?}",
        m.notes
    );
}

#[test]
fn render_looks_for_an_unknown_sequence_in_includes_then_fails_as_usage() {
    let tmp = tempfile::tempdir().unwrap();
    tree(tmp.path());
    let arg = tmp.path().join("models/test/box.mdl").display().to_string();
    let opts = RenderOptions {
        size: 32,
        sequence: Some("run_all_01".into()),
        ..Default::default()
    };
    let err = render(&arg, &opts).unwrap_err();
    assert_eq!(err.exit_code(), prybar_service::ExitCode::Usage);
    assert!(err.to_string().contains("run_all_01"), "{err}");
    // An include that is not found is named in the error.
    std::fs::remove_file(tmp.path().join("models/test/inc.mdl")).unwrap();
    let err = render(&arg, &opts).unwrap_err().to_string();
    assert!(err.contains("$includemodel models/test/inc.mdl"), "{err}");
}
